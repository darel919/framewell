#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub id: u32,
    pub size: Option<u64>,
    pub len: usize,
}

pub fn header(data: &[u8]) -> Option<Header> {
    let (id, id_len) = element_id(data)?;
    let (size, size_len) = element_size(data.get(id_len..)?)?;
    Some(Header {
        id,
        size,
        len: id_len + size_len,
    })
}

pub fn children(mut data: &[u8]) -> Option<Vec<(u32, &[u8])>> {
    let mut found = Vec::new();
    while !data.is_empty() {
        let head = header(data)?;
        let rest = data.get(head.len..)?;
        let size = match head.size {
            Some(size) => usize::try_from(size).ok()?,
            None => rest.len(),
        };
        found.push((head.id, rest.get(..size)?));
        data = rest.get(size..)?;
    }
    Some(found)
}

pub fn uint(body: &[u8]) -> Option<u64> {
    if body.len() > 8 {
        return None;
    }
    Some(
        body.iter()
            .fold(0u64, |value, &byte| (value << 8) | u64::from(byte)),
    )
}

pub fn data_vint(data: &[u8]) -> Option<(u64, usize)> {
    let first = *data.first()?;
    let len = vint_len(first)?;
    let mask = 0xFFu8.checked_shr(len as u32).unwrap_or(0);
    let value = data
        .get(..len)?
        .iter()
        .enumerate()
        .fold(0u64, |value, (index, &byte)| {
            let bits = if index == 0 { byte & mask } else { byte };
            (value << 8) | u64::from(bits)
        });
    let unknown = (1u64 << (7 * len)) - 1;
    (value != unknown).then_some((value, len))
}

pub fn float(body: &[u8]) -> Option<f64> {
    match body.len() {
        4 => Some(f64::from(f32::from_be_bytes(body.try_into().ok()?))),
        8 => Some(f64::from_be_bytes(body.try_into().ok()?)),
        _ => None,
    }
}

fn vint_len(first: u8) -> Option<usize> {
    let len = first.leading_zeros() as usize + 1;
    (len <= 8).then_some(len)
}

fn element_id(data: &[u8]) -> Option<(u32, usize)> {
    let len = vint_len(*data.first()?)?;
    if len > 4 {
        return None;
    }
    let id = data
        .get(..len)?
        .iter()
        .fold(0u32, |id, &byte| (id << 8) | u32::from(byte));
    Some((id, len))
}

fn element_size(data: &[u8]) -> Option<(Option<u64>, usize)> {
    let first = *data.first()?;
    let len = vint_len(first)?;
    let mask = 0xFFu8.checked_shr(len as u32).unwrap_or(0);
    let value = data
        .get(..len)?
        .iter()
        .enumerate()
        .fold(0u64, |value, (index, &byte)| {
            let bits = if index == 0 { byte & mask } else { byte };
            (value << 8) | u64::from(bits)
        });
    let unknown = (1u64 << (7 * len)) - 1;
    Some((Some(value).filter(|value| *value != unknown), len))
}
