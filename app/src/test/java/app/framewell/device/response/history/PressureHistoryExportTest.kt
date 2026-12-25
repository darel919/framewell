package app.framewell.device.response.history

import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponse
import org.junit.Assert.assertEquals
import org.junit.Test

class PressureHistoryExportTest {
    @Test
    fun exportListsEveryRecordAndRedactsPathsAndUrisWithoutTouchingPlainText() {
        val records = listOf(
            PressureHistoryRecord(
                atMs = 1_000L,
                level = PressureLevel.Reduce,
                score = 0.62f,
                responses = setOf(PressureResponse.PauseMlJobs, PressureResponse.LowerPreviewStep),
                note = "Proxy /storage/emulated/0/DCIM/clip one.mp4 queued",
            ),
            PressureHistoryRecord(
                atMs = 11_000L,
                level = PressureLevel.Pause,
                score = 0.9f,
                responses = setOf(PressureResponse.PauseExportAtCheckpoint),
                note = "Export from content://media/external/video/media/42 paused, cache clips/intro.mp4",
            ),
        )

        assertEquals(
            listOf(
                "Pressure history: 2 records",
                "1000 ms | Reduce | score 0.62 | responses LowerPreviewStep,PauseMlJobs | Proxy <path> queued",
                "11000 ms | Pause | score 0.9 | responses PauseExportAtCheckpoint | " +
                    "Export from <content-uri> paused, cache <path>",
            ).joinToString("\n"),
            PressureHistoryExport.export(records),
        )
    }
}
