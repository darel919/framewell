package app.framewell

import java.io.File

internal fun coreFixture(name: String): String = File("../core/tests/fixtures", name).readText()
