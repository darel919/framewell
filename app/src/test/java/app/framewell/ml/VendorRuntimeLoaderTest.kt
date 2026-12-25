package app.framewell.ml

import app.framewell.device.Reading
import org.junit.Assert.assertEquals
import org.junit.Test

class VendorRuntimeLoaderTest {
    @Test
    fun absentVendorRuntimeIsReportedWithTheLoaderError() {
        val vendor = VendorRuntimeLoader("libvendor-npu.so") { throw UnsatisfiedLinkError("library not found") }

        assertEquals(
            Reading.Unavailable("Vendor runtime libvendor-npu.so is not available: library not found"),
            vendor.load(),
        )
    }
}
