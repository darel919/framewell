package app.framewell.export

import app.framewell.engine.CoreJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ExportQueueWireTest {
    @Test
    fun queueReplyKeepsCoreStatusAndIgnoresNewerFields() {
        val reply = CoreJson.format.decodeFromString(
            QueueReply.serializer(),
            """
            {
              "queue": "{}",
              "job": {"id": "e1", "outputName": "cut.mp4", "status": "queued", "sequenceId": "s1",
                      "snapshotSha256": "abc", "presetId": "p", "hdrOverride": "hlg", "audioOnly": false},
              "interrupted": ["e0"],
              "discardsOutput": true,
              "futureField": 7
            }
            """.trimIndent(),
        )
        assertEquals(QueueStatus.Queued, reply.job?.status)
        assertEquals("hlg", reply.job?.hdrOverride)
        assertNull(reply.refusal)
        assertEquals(listOf("e0"), reply.interrupted)
        assertTrue(reply.discardsOutput)
    }

    @Test
    fun queueDocumentDecodesEachCoreStatusName() {
        val document = CoreJson.format.decodeFromString(
            QueueDocument.serializer(),
            """{"jobs": [{"id": "a", "outputName": "a.mp4", "status": "blocked", "sequenceId": "s",
                          "snapshotSha256": "h", "presetId": "p", "audioOnly": true}]}""",
        )
        assertEquals(QueueStatus.Blocked, document.jobs.single().status)
    }

    @Test
    fun pendingExportKeepsItsSelectedHdrTransferAcrossRecovery() {
        val original = PendingExport(presetId = "hdr", audioOnly = false, hdrOverride = "hlg")
        val encoded = CoreJson.format.encodeToString(PendingExport.serializer(), original)
        val recovered = CoreJson.format.decodeFromString(PendingExport.serializer(), encoded)
        assertEquals("hlg", recovered.hdrOverride)
    }
}
