import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("org.jetbrains.kotlin.plugin.serialization")
}

val ndkRelease = "29.0.14206865"
val rustAbis = mapOf("arm64-v8a" to "aarch64-linux-android")

android {
    namespace = "app.framewell"
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }
    ndkVersion = ndkRelease

    defaultConfig {
        applicationId = "app.framewell"
        minSdk = 31
        targetSdk = 37
        versionCode = providers.environmentVariable("FRAMEWELL_VERSION_CODE").orNull?.toInt() ?: 1
        versionName = providers.environmentVariable("FRAMEWELL_VERSION_NAME").orNull ?: "0.1.0"
        ndk { abiFilters += rustAbis.keys }
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            val keys = rootProject.file("keystore.properties")
            if (keys.exists()) {
                val props = Properties().apply { keys.inputStream().use(::load) }
                signingConfig = signingConfigs.create("release") {
                    storeFile = rootProject.file(props.getProperty("storeFile"))
                    storePassword = props.getProperty("storePassword")
                    keyAlias = props.getProperty("keyAlias")
                    keyPassword = props.getProperty("keyPassword")
                }
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures { compose = true }
    androidResources { noCompress += listOf("om") }
    sourceSets["main"].jniLibs.directories.add("build/rustJniLibs")
    sourceSets["main"].jniLibs.directories.add("vendor/huawei-npu/jniLibs")
    sourceSets["main"].jniLibs.directories.add("build/huawei-npu-bridge/jniLibs")
    sourceSets["main"].jniLibs.directories.add("build/huawei-npu-libcxx/jniLibs")
    sourceSets["main"].assets.directories.add("vendor/huawei-npu/assets")
    sourceSets["main"].kotlin.directories.add("build/generated/boundary/kotlin")
}

val generateBoundary = tasks.register<Exec>("generateBoundary") {
    val cargo = System.getenv("CARGO") ?: "${System.getProperty("user.home")}/.cargo/bin/cargo"
    workingDir = rootProject.file("core")
    commandLine(cargo, "run", "--quiet", "--bin", "generate_boundary", "--", layout.buildDirectory.dir("generated/boundary").get().asFile.absolutePath)
}

tasks.named("preBuild") { dependsOn(generateBoundary) }
tasks.withType<org.jetbrains.kotlin.gradle.tasks.KotlinCompilationTask<*>>().configureEach { dependsOn(generateBoundary) }

val buildRust = tasks.register("buildRust")

rustAbis.forEach { (abi, target) ->
    val host = if (System.getProperty("os.name").startsWith("Mac")) "darwin-x86_64" else "linux-x86_64"
    val sdk = Properties().apply { rootProject.file("local.properties").takeIf { it.exists() }?.inputStream()?.use(::load) }
        .getProperty("sdk.dir") ?: System.getenv("ANDROID_HOME")
    val linker = "$sdk/ndk/$ndkRelease/toolchains/llvm/prebuilt/$host/bin/${target}31-clang"
    val cargo = System.getenv("CARGO") ?: "${System.getProperty("user.home")}/.cargo/bin/cargo"
    val compile = tasks.register<Exec>("cargo_$abi") {
        workingDir = rootProject.file("core")
        environment("CARGO_TARGET_${target.uppercase().replace('-', '_')}_LINKER", linker)
        environment("RUSTFLAGS", "-C link-arg=-Wl,-z,max-page-size=16384")
        commandLine(cargo, "build", "--release", "--lib", "--target", target)
    }
    val copy = tasks.register<Copy>("copyRust_$abi") {
        dependsOn(compile)
        from(rootProject.file("core/target/$target/release/libframewell_core.so"))
        into(layout.projectDirectory.dir("build/rustJniLibs/$abi"))
    }
    buildRust.configure { dependsOn(copy) }
}

tasks.named("preBuild") { dependsOn(buildRust) }

val npuDirectory = layout.projectDirectory.dir("vendor/huawei-npu")
val npuJniLibs = npuDirectory.dir("jniLibs/arm64-v8a")
val npuBridge = layout.projectDirectory.dir("build/huawei-npu-bridge/jniLibs/arm64-v8a")
val npuLibcxx = layout.projectDirectory.dir("build/huawei-npu-libcxx/jniLibs/arm64-v8a")
val npuHost = if (System.getProperty("os.name").startsWith("Mac")) "darwin-x86_64" else "linux-x86_64"
val npuSdk = Properties().apply { rootProject.file("local.properties").takeIf { it.exists() }?.inputStream()?.use(::load) }
    .getProperty("sdk.dir") ?: System.getenv("ANDROID_HOME")
val npuNdk = "$npuSdk/ndk/$ndkRelease/toolchains/llvm/prebuilt/$npuHost"
val npuPresent = { npuDirectory.file("include/HiAiModelManagerService.h").asFile.exists() }

val buildHuaweiNpuBridge = tasks.register<Exec>("buildHuaweiNpuBridge") {
    onlyIf { npuPresent() }
    workingDir = projectDir
    doFirst { npuBridge.asFile.mkdirs() }
    commandLine(
        "$npuNdk/bin/aarch64-linux-android31-clang++",
        "-std=c++17", "-fPIC", "-shared", "-O2", "-Wall", "-Wextra",
        "-Wl,-soname,libframewell_npu.so", "-Wl,-z,max-page-size=16384", "-Wl,--no-undefined",
        "-I", npuDirectory.dir("include").asFile.path,
        "-L", npuJniLibs.asFile.path,
        "-o", npuBridge.file("libframewell_npu.so").asFile.path,
        file("src/main/cpp/huawei_npu/npu_jni.cpp").path,
        "-lhiai",
    )
}

val stageHuaweiNpuLibcxx = tasks.register<Copy>("stageHuaweiNpuLibcxx") {
    onlyIf { npuPresent() }
    from("$npuNdk/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so")
    into(npuLibcxx)
}

tasks.named("preBuild") { dependsOn(buildHuaweiNpuBridge, stageHuaweiNpuLibcxx) }

dependencies {
    val media3 = "1.11.2"
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.1")
    implementation("androidx.documentfile:documentfile:1.1.0")
    implementation("androidx.media3:media3-common:$media3")
    implementation("androidx.media3:media3-exoplayer:$media3")
    implementation("androidx.media3:media3-transformer:$media3")
    implementation("androidx.media3:media3-effect:$media3")
    implementation("androidx.media3:media3-ui:$media3")
    implementation("androidx.media3:media3-muxer:$media3")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.9.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
    implementation(libs.litert)
    implementation(libs.litert.gpu)

    testImplementation(libs.junit)
}
