package app.framewell.media

import app.framewell.coreFixture
import app.framewell.engine.CoreJson
import app.framewell.media.source.SourceInfo
import app.framewell.model.Media
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class RelinkFixtureTest {
    @Test
    fun relinkIdentityGivesTheSameAnswersAsCore() {
        val fixture = CoreJson.format.decodeFromString(
            RelinkFixture.serializer(),
            coreFixture("relink_identity.json"),
        )
        assertTrue(fixture.cases.isNotEmpty())
        fixture.cases.forEach { case ->
            val media = Media(
                id = "clip",
                name = case.media.name,
                sizeBytes = case.media.sizeBytes,
                modifiedMs = case.media.modifiedMs,
                edgeHash = case.media.edgeHash,
            )
            val candidate = case.candidate
            val source = SourceInfo(
                name = candidate.name,
                sizeBytes = candidate.sizeBytes,
                modifiedMs = candidate.modifiedMs,
                virtual = false,
            )
            assertEquals(case.name, case.relinks, source.isSameSourceAs(media) { candidate.edgeHash })
        }
    }
}

@Serializable
private data class Identity(
    val name: String,
    val sizeBytes: Long,
    val modifiedMs: Long,
    val edgeHash: String,
)

@Serializable
private data class RelinkCase(
    val name: String,
    val media: Identity,
    val candidate: Identity,
    val relinks: Boolean,
)

@Serializable
private data class RelinkFixture(val cases: List<RelinkCase>)
