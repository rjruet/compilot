// Lekhok / compilot CI on the local Jenkins (Docker controller).
// Stage commands mirror .github/workflows/ci.yml from the repo.
// Run this as a Pipeline job after: docker compose up -d in this directory.
//
// Final build outputs are copied to:
//   C:\My_Java_Home\githubJenkin\build-output\<module>\<platform>\<version>\
// where <version> = b<BUILD_NUMBER>-<short-commit-sha> (one folder per build).

pipeline {
    agent any

    triggers {
        // Poll GitHub for new commits every ~2 minutes (works without a public webhook URL).
        pollSCM('H/2 * * * *')
    }

    stages {
        stage('core') {
            agent { label 'windows' }
            steps {
                bat 'cargo fmt --manifest-path core/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path core/Cargo.toml --all-targets'
                // Report-only: numbers for release notes; a slow runner must not fail the job.
                bat 'cargo run --release --manifest-path core/Cargo.toml --example predict_bench'
            }
        }

        stage('bench') {
            agent { label 'windows' }
            steps {
                bat 'cargo test --manifest-path bench/Cargo.toml'
                bat 'cargo run --release --manifest-path bench/Cargo.toml -- --check'
                bat 'cargo run --release --manifest-path bench/Cargo.toml --bin langpacks'
                bat 'cargo run --release --manifest-path bench/Cargo.toml --bin ablation'
                script {
                    def out = "C:\\My_Java_Home\\githubJenkin\\build-output\\bench\\windows\\${versionTag()}"
                    bat "if not exist \"${out}\" mkdir \"${out}\""
                    bat "copy /Y \"bench\\results\\latest.json\" \"${out}\\latest.json\""
                    bat "echo build=%BUILD_NUMBER% commit=%GIT_COMMIT% branch=%GIT_BRANCH%> \"${out}\\build-info.txt\""
                }
            }
        }

        stage('desktop') {
            agent { label 'windows' }
            steps {
                dir('desktop') {
                    bat 'npm ci'
                    bat 'npm run build'
                    bat 'npm test'
                }
                bat 'cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path desktop/src-tauri/Cargo.toml'
                // Build the Windows app and NSIS installer (mirrors the GitHub desktop-installer job).
                dir('desktop') {
                    bat 'npx tauri build'
                }
                script {
                    def out = "C:\\My_Java_Home\\githubJenkin\\build-output\\desktop\\windows\\${versionTag()}"
                    bat "if not exist \"${out}\" mkdir \"${out}\""
                    bat "copy /Y \"desktop\\src-tauri\\target\\release\\lekhok-desktop.exe\" \"${out}\\lekhok-desktop.exe\""
                    bat "copy /Y \"desktop\\src-tauri\\target\\release\\bundle\\nsis\\*.exe\" \"${out}\\\""
                    bat "echo build=%BUILD_NUMBER% commit=%GIT_COMMIT% branch=%GIT_BRANCH%> \"${out}\\build-info.txt\""
                }
            }
        }

        stage('caret-icon') {
            agent { label 'windows' }
            steps {
                bat 'cargo fmt --manifest-path desktop/caret-icon/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path desktop/caret-icon/Cargo.toml'
            }
        }

        stage('windows-ime') {
            agent { label 'windows' }
            steps {
                bat 'cargo fmt --manifest-path windows-ime/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path windows-ime/Cargo.toml'
                bat 'cargo build --release --manifest-path windows-ime/Cargo.toml'
                script {
                    def out = "C:\\My_Java_Home\\githubJenkin\\build-output\\windows-ime\\windows\\${versionTag()}"
                    bat "if not exist \"${out}\" mkdir \"${out}\""
                    bat "copy /Y \"windows-ime\\target\\release\\lekhok_ime.dll\" \"${out}\\lekhok_ime.dll\""
                    bat "echo build=%BUILD_NUMBER% commit=%GIT_COMMIT% branch=%GIT_BRANCH%> \"${out}\\build-info.txt\""
                }
            }
        }

        stage('ffi') {
            agent { label 'built-in' }
            steps {
                sh 'cargo test --manifest-path core-ffi/Cargo.toml'
                // The mobile library must build without the AI/network stack.
                sh 'cargo test --manifest-path core/Cargo.toml --no-default-features'
            }
        }

        stage('android') {
            agent { label 'built-in' }
            environment {
                JAVA_HOME = '/opt/java/jdk21' // Java 21 LTS JDK (Gradle/Kotlin compatibility)
                ANDROID_HOME = '/opt/android-sdk' // Android SDK installed in the controller
                ANDROID_SDK_ROOT = '/opt/android-sdk'
            }
            steps {
                dir('android') {
                    sh 'chmod +x gradlew && ./gradlew :app:assembleDebug'
                    sh 'chmod +x gradlew && ./gradlew :app:assembleDebugAndroidTest'
                    sh 'unzip -l app/build/outputs/apk/debug/app-debug.apk | grep -q liblekhok_core_ffi.so'
                    // Stage the APKs inside the controller volume for the publish stage.
                    script {
                        def out = "/var/jenkins_home/build-output/android/android/${versionTag()}"
                        sh "mkdir -p ${out} && cp app/build/outputs/apk/debug/app-debug.apk app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk ${out}/"
                        sh "printf 'build=%s commit=%s branch=%s' \"\$BUILD_NUMBER\" \"\$GIT_COMMIT\" \"\$GIT_BRANCH\" > ${out}/build-info.txt"
                    }
                }
            }
        }

        // Copy container-built artifacts out to the Windows host.
        stage('publish') {
            agent { label 'windows' }
            steps {
                script {
                    def rel = "android\\android\\${versionTag()}"
                    def out = "C:\\My_Java_Home\\githubJenkin\\build-output\\${rel}"
                    bat "if not exist \"${out}\" mkdir \"${out}\""
                    bat "\"C:\\Program Files\\Docker\\Docker\\resources\\bin\\docker.exe\" cp jenkins-cicd:/var/jenkins_home/build-output/android/android/${versionTag()}/app-debug.apk \"${out}\\app-debug.apk\""
                    bat "\"C:\\Program Files\\Docker\\Docker\\resources\\bin\\docker.exe\" cp jenkins-cicd:/var/jenkins_home/build-output/android/android/${versionTag()}/app-debug-androidTest.apk \"${out}\\app-debug-androidTest.apk\""
                    bat "\"C:\\Program Files\\Docker\\Docker\\resources\\bin\\docker.exe\" cp jenkins-cicd:/var/jenkins_home/build-output/android/android/${versionTag()}/build-info.txt \"${out}\\build-info.txt\""
                }
            }
        }
    }
}

// One version folder per build: b<number>-<short-sha>
def versionTag() {
    def sha = env.GIT_COMMIT ?: 'local'
    return "b${env.BUILD_NUMBER}-${sha.take(7)}"
}
