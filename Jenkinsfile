// Lekhok / compilot CI on the local Jenkins (Docker controller).
// Stage commands mirror .github/workflows/ci.yml from the repo.
// Run this as a Pipeline job after: docker compose up -d in this directory.

pipeline {
    agent any


    stages {
        stage('core') {
            agent any // TODO: use Windows agent for Windows-specific stages
            steps {
                bat 'cargo fmt --manifest-path core/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path core/Cargo.toml --all-targets'
                // Report-only: numbers for release notes; a slow runner must not fail the job.
                bat 'cargo run --release --manifest-path core/Cargo.toml --example predict_bench'
            }
        }

        stage('bench') {
            agent any // TODO: use Windows agent for Windows-specific stages
            steps {
                bat 'cargo test --manifest-path bench/Cargo.toml'
                bat 'cargo run --release --manifest-path bench/Cargo.toml -- --check'
                bat 'cargo run --release --manifest-path bench/Cargo.toml --bin langpacks'
                bat 'cargo run --release --manifest-path bench/Cargo.toml --bin ablation'
            }
        }

        stage('desktop') {
            agent any // TODO: use Windows agent for Windows-specific stages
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
            agent any // TODO: use Windows agent for Windows-specific stages
            steps {
                bat 'cargo fmt --manifest-path desktop/caret-icon/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path desktop/caret-icon/Cargo.toml'
            }
        }

        stage('windows-ime') {
            agent any // TODO: use Windows agent for Windows-specific stages
            steps {
                bat 'cargo fmt --manifest-path windows-ime/Cargo.toml --all -- --check'
                bat 'cargo test --manifest-path windows-ime/Cargo.toml'
                bat 'cargo build --release --manifest-path windows-ime/Cargo.toml'
            }
        }

        stage('ffi') {
            agent any // TODO: use Linux agent
            steps {
                sh 'cargo test --manifest-path core-ffi/Cargo.toml'
                // The mobile library must build without the AI/network stack.
                sh 'cargo test --manifest-path core/Cargo.toml --no-default-features'
            }
        }

        stage('android') {
            agent any // TODO: use Linux agent
            environment {
                JAVA_HOME = '/usr/lib/jvm/java-21-temurin-openjdk-amd64' // or wherever Java 21 is
            }
            steps {
                dir('android') {
                    sh './gradlew :app:assembleDebug'
                    sh './gradlew :app:assembleDebugAndroidTest'
                    sh 'unzip -l app/build/outputs/apk/debug/app-debug.apk | grep -q liblekhok_core_ffi.so'
                }
            }
        }
    }
}





