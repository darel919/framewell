use super::egl;
use super::gl;
use crate::render::gpu_timing::FrameGpuTime;
use std::collections::VecDeque;
use std::ffi::{CStr, c_void};

const POOL_SIZE: usize = 4;
const EXTENSIONS: u32 = 0x1F03;
const EXTENSION: &str = "GL_EXT_disjoint_timer_query";
const TIME_ELAPSED: u32 = 0x88BF;
const GPU_DISJOINT: u32 = 0x8FBB;
const QUERY_RESULT: u32 = 0x8866;
const QUERY_RESULT_AVAILABLE: u32 = 0x8867;
const UNAVAILABLE: &str =
    "renderer.unavailable: GL_EXT_disjoint_timer_query is not exposed by this OpenGL ES context";
const CREATE_FAILED: &str = "renderer.unavailable: GPU timer queries could not be created";

type QueryResult = unsafe extern "C" fn(u32, u32, *mut u64);

pub struct Timer {
    state: Result<Queries, &'static str>,
}

struct Queries {
    ids: [u32; POOL_SIZE],
    free: Vec<u32>,
    flights: VecDeque<Flight>,
    active: Option<u32>,
    result: QueryResult,
}

#[derive(Clone, Copy)]
struct Flight {
    id: u32,
    tainted: bool,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            state: Queries::create(),
        }
    }
}

impl Timer {
    pub fn begin(&mut self) {
        if let Ok(queries) = &mut self.state {
            queries.begin();
        }
    }

    pub fn end(&mut self) {
        if let Ok(queries) = &mut self.state {
            queries.end();
        }
    }

    pub fn collect(&mut self) -> Option<FrameGpuTime> {
        match &mut self.state {
            Ok(queries) => queries.collect().map(FrameGpuTime::Measured),
            Err(reason) => Some(FrameGpuTime::Unavailable(reason)),
        }
    }
}

impl Queries {
    fn create() -> Result<Self, &'static str> {
        if !extension_listed() {
            return Err(UNAVAILABLE);
        }
        let address = egl::proc_address(c"glGetQueryObjectui64vEXT");
        if address.is_null() {
            return Err(UNAVAILABLE);
        }
        let result = unsafe { std::mem::transmute::<*const c_void, QueryResult>(address) };
        let mut ids = [0u32; POOL_SIZE];
        clear_errors();
        unsafe { gl::glGenQueries(POOL_SIZE as i32, ids.as_mut_ptr()) };
        if unsafe { gl::glGetError() } != 0 {
            return Err(CREATE_FAILED);
        }
        Ok(Self {
            ids,
            free: ids.to_vec(),
            flights: VecDeque::new(),
            active: None,
            result,
        })
    }

    fn begin(&mut self) {
        let Some(id) = self.free.pop() else {
            return;
        };
        unsafe { gl::glBeginQuery(TIME_ELAPSED, id) };
        self.active = Some(id);
    }

    fn end(&mut self) {
        let Some(id) = self.active.take() else {
            return;
        };
        unsafe { gl::glEndQuery(TIME_ELAPSED) };
        self.flights.push_back(Flight { id, tainted: false });
    }

    fn collect(&mut self) -> Option<u64> {
        if gpu_disjoint() {
            for flight in &mut self.flights {
                flight.tainted = true;
            }
        }
        let mut latest = None;
        while let Some(&flight) = self.flights.front() {
            if !result_available(flight.id) {
                break;
            }
            self.flights.pop_front();
            self.free.push(flight.id);
            if !flight.tainted {
                latest = Some(self.elapsed_ns(flight.id));
            }
        }
        latest
    }

    fn elapsed_ns(&self, id: u32) -> u64 {
        let mut ns = 0u64;
        unsafe { (self.result)(id, QUERY_RESULT, &mut ns) };
        ns
    }
}

impl Drop for Queries {
    fn drop(&mut self) {
        unsafe { gl::glDeleteQueries(POOL_SIZE as i32, self.ids.as_ptr()) };
    }
}

fn extension_listed() -> bool {
    let text = unsafe { gl::glGetString(EXTENSIONS) };
    !text.is_null()
        && unsafe { CStr::from_ptr(text) }
            .to_str()
            .is_ok_and(|names| names.split_whitespace().any(|name| name == EXTENSION))
}

fn clear_errors() {
    for _ in 0..8 {
        if unsafe { gl::glGetError() } == 0 {
            return;
        }
    }
}

fn gpu_disjoint() -> bool {
    let mut flag = 0i32;
    unsafe { gl::glGetIntegerv(GPU_DISJOINT, &mut flag) };
    flag != 0
}

fn result_available(id: u32) -> bool {
    let mut ready = 0u32;
    unsafe { gl::glGetQueryObjectuiv(id, QUERY_RESULT_AVAILABLE, &mut ready) };
    ready != 0
}
