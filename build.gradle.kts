plugins {
    idea
    id("java-library")
    alias(libs.plugins.shadow)
    alias(libs.plugins.run.paper)
    alias(libs.plugins.lombok)
}

fun prapiProperty(name: String): String = rootProject.property("$group.$name")!! as String

repositories {
    mavenCentral()
    maven("https://repo.papermc.io/repository/maven-public/")
}

dependencies {
    compileOnly(libs.paper.api)

    implementation(libs.dagger)
    annotationProcessor(libs.dagger.compiler)
}

java {
    toolchain.languageVersion = JavaLanguageVersion.of(25)
}

tasks {
    runServer {
        minecraftVersion(libs.versions.minecraft.get())
        jvmArgs("-Xms2G", "-Xmx2G", "-Dcom.mojang.eula.agree=true")
    }

    val buildDevRustLib = register<Exec>("buildDevRustLib") {
        description = "Build the Rust library with the 'dev' profile"

        val crateName = prapiProperty("dylib-crate")
        commandLine("cargo", "build", "-p", crateName, "--profile", "dev")
    }

    val copyDevRustLib = register<ProcessResources>("copyDevRustLib") {
        description = "Copy the 'dev' profile Rust library to the resources"
        dependsOn(buildDevRustLib)

        val path = project.layout.projectDirectory.file(prapiProperty("dylib-path.dev"))
        from(path)
        into(sourceSets.main.get().output.resourcesDir!!.path)
    }

    val buildReleaseRustLib = register<Exec>("buildReleaseRustLib") {
        description = "Build the Rust library with the 'release' profile"

        val crateName = prapiProperty("dylib-crate")
        commandLine("cargo", "build", "-p", crateName, "--profile", "dev")
    }

    val copyReleaseRustLib = register<ProcessResources>("copyReleaseRustLib") {
        description = "Copy the 'release' profile Rust library to the resources"
        dependsOn(buildReleaseRustLib)

        val path = project.layout.projectDirectory.file(prapiProperty("dylib-path.release"))
        from(path)
        into(sourceSets.main.get().output.resourcesDir!!.path)
    }

    processResources {
        mustRunAfter(copyDevRustLib, copyReleaseRustLib)

        val props = mapOf("version" to version, "description" to project.description)
        filesMatching("paper-plugin.yml") {
            expand(props)
        }
    }

    shadowJar {
        relocate("com.google.dagger", "$group.shadow.dagger")
    }

    jar {
        enabled = false
    }

    build {
        dependsOn(shadowJar)
    }

    register("assembleDev") {
        description = "Build the plugin, include Rust library built with the 'dev' profile"
        group = "build"

        dependsOn(assemble, copyDevRustLib)
    }

    register("assembleRelease") {
        description = "Build the plugin, include Rust library built with the 'release' profile"
        group = "build"

        dependsOn(assemble, copyReleaseRustLib)
    }
}
