package app.framewell.ml

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class VendorRuntimeTest {
    @Test
    fun absentVendorRuntimeReportsTheLoadError() {
        assertEquals(
            "library not found",
            VendorRuntime.loadFailure("hiai") { throw UnsatisfiedLinkError("library not found") },
        )
    }

    @Test
    fun loadedVendorRuntimeReportsNoFailure() {
        assertNull(VendorRuntime.loadFailure("hiai") {})
    }
}
