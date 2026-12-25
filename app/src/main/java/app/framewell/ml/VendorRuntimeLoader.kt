package app.framewell.ml

import app.framewell.device.Reading

internal class VendorRuntimeLoader(
    private val libraryName: String,
    private val openLibrary: (String) -> Unit,
) {
    fun load(): Reading<Unit> = try {
        openLibrary(libraryName)
        Reading.Available(Unit)
    } catch (failure: Exception) {
        unavailable(failure)
    } catch (failure: LinkageError) {
        unavailable(failure)
    }

    private fun unavailable(failure: Throwable): Reading<Unit> =
        Reading.Unavailable("Vendor runtime $libraryName is not available: ${failure.reasonText()}")
}
