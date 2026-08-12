//! Integration tests for dockerdiff.
//!
//! Test workflow:
//! 1. Build demo-v1 and demo-v2 Docker images
//! 2. `docker save` both to tar files
//! 3. Run `dockerdiff diff demo-v1.tar demo-v2.tar -o test.delta`
//! 4. Run `dockerdiff patch demo-v1.tar test.delta -o v2.tar`
//! 5. `docker load v2.tar` and `docker run demo:v2`
//! 6. Verify HTTP responses match v2

#[cfg(test)]
mod tests {
    // TODO: add integration tests
}
