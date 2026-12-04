// Lekhok / compilot CI on the local Jenkins (Docker controller).
// Stage commands mirror .github/workflows/ci.yml from the repo.
// Run this as a Pipeline job after: docker compose up -d in this directory.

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
                }
            }
        }
    }
}















