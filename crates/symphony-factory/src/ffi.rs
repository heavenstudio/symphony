//! C ownership boundary. Only this module dereferences foreign pointers.
#![expect(
    unsafe_code,
    reason = "C ABI converts caller-owned C strings and returns explicitly freed Rust allocations"
)]
use std::ffi::{CStr, CString, c_char};

/// Execute one command. Both arguments must point to NUL-terminated UTF-8 strings valid for this
/// call, or be null (a reported error). Returns an owned JSON envelope; free it exactly once.
/// No Rust panic unwinds into the caller.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn symphony_factory_call(
    path: *const c_char,
    request: *const c_char,
) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if path.is_null() || request.is_null() {
            return Err("Null argument".to_owned());
        }
        // SAFETY: The caller contract requires a NUL-terminated string for each non-null pointer.
        let path = unsafe { CStr::from_ptr(path) }
            .to_str()
            .map_err(|e| e.to_string())?;
        // SAFETY: The caller contract requires a NUL-terminated string for each non-null pointer.
        let request = unsafe { CStr::from_ptr(request) }
            .to_str()
            .map_err(|e| e.to_string())?;
        super::Factory::open(path)?.execute(request)
    })
    .unwrap_or_else(|_| Err("Factory panic".to_owned()));
    let envelope = match result {
        Ok(value) => format!("{{\"ok\":true,\"value\":{value}}}"),
        Err(error) => serde_json::json!({"ok":false,"error":error}).to_string(),
    };
    CString::new(envelope)
        .expect("JSON escapes NUL bytes")
        .into_raw()
}

/// Free a pointer returned by `symphony_factory_call` exactly once; null is accepted.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn symphony_factory_free(value: *mut c_char) {
    if !value.is_null() {
        // SAFETY: The caller must return an unfreed allocation from symphony_factory_call.
        drop(unsafe { CString::from_raw(value) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_bridge_owns_results_and_reports_invalid_arguments() {
        let path = CString::new(":memory:").unwrap();
        let request = CString::new(r#"{"version":1,"op":"list"}"#).unwrap();
        // SAFETY: Both pointers are valid NUL-terminated strings until after the call.
        let result = unsafe { symphony_factory_call(path.as_ptr(), request.as_ptr()) };
        // SAFETY: The returned allocation remains alive until freed below.
        let envelope: serde_json::Value =
            serde_json::from_slice(unsafe { CStr::from_ptr(result) }.to_bytes()).unwrap();
        assert_eq!(envelope["ok"], true);
        assert_eq!(envelope["value"]["tasks"], serde_json::json!([]));
        // SAFETY: This pointer is an unfreed allocation returned by the bridge.
        unsafe { symphony_factory_free(result) };
        // SAFETY: Null arguments are explicitly allowed and reported by the bridge.
        let result = unsafe { symphony_factory_call(std::ptr::null(), std::ptr::null()) };
        // SAFETY: The returned allocation remains alive until freed below.
        let envelope: serde_json::Value =
            serde_json::from_slice(unsafe { CStr::from_ptr(result) }.to_bytes()).unwrap();
        assert_eq!(envelope["ok"], false);
        assert_eq!(envelope["error"], "Null argument");
        // SAFETY: This pointer is unfreed and null is accepted by the free contract.
        unsafe { symphony_factory_free(result) };
        // SAFETY: Null is explicitly accepted by the free contract.
        unsafe { symphony_factory_free(std::ptr::null_mut()) };
    }

    #[test]
    fn invalid_utf8_and_json_are_error_envelopes() {
        let valid = CString::new(":memory:").unwrap();
        let invalid = CString::from_vec_with_nul(vec![0xff, 0]).unwrap();
        let malformed = CString::new("not JSON").unwrap();
        for (path, request) in [(&invalid, &valid), (&valid, &invalid), (&valid, &malformed)] {
            // SAFETY: The C strings remain allocated for the call, including invalid UTF-8.
            let result = unsafe { symphony_factory_call(path.as_ptr(), request.as_ptr()) };
            // SAFETY: The returned allocation remains alive until freed below.
            let envelope: serde_json::Value =
                serde_json::from_slice(unsafe { CStr::from_ptr(result) }.to_bytes()).unwrap();
            assert_eq!(envelope["ok"], false);
            assert!(envelope["error"].is_string());
            // SAFETY: This pointer is an unfreed bridge allocation.
            unsafe { symphony_factory_free(result) };
        }
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use serde_json::{Value, json};

    fn call(path: &str, command: &Value) -> Value {
        let path = CString::new(path).unwrap();
        let command = CString::new(command.to_string()).unwrap();
        // SAFETY: Both strings live through the call.
        let result = unsafe { symphony_factory_call(path.as_ptr(), command.as_ptr()) };
        assert!(!result.is_null());
        // SAFETY: The returned allocation is live until freed below.
        let envelope =
            serde_json::from_slice(unsafe { CStr::from_ptr(result) }.to_bytes()).unwrap();
        // SAFETY: This is an unfreed allocation from the bridge, freed exactly once.
        unsafe { symphony_factory_free(result) };
        envelope
    }

    #[test]
    fn each_c_call_reopens_the_same_authority_and_returns_owned_errors() {
        let fixture = crate::tests::Database::new();
        let path = fixture.0.to_str().unwrap();
        let a = call(path, &json!({"version":1,"op":"list"}))["value"]["factory"].clone();
        let create = json!({"version":1,"op":"create","factory":a,"request_id":"ffi","title":"C task","body":"draft"});
        let receipt = call(path, &create);
        assert_eq!(receipt["ok"], true);
        assert_eq!(call(path, &create), receipt);
        let listed = call(path, &json!({"version":1,"op":"list"}));
        assert_eq!(listed["value"]["factory"], a);
        assert_eq!(
            listed["value"]["tasks"][0],
            receipt["value"]["result"]["task"]
        );
        let mut wrong = create;
        wrong["factory"] = json!("wrong");
        assert_eq!(
            call(path, &wrong),
            json!({"ok":false,"error":"Wrong factory authority"})
        );
        let absent = fixture.0.parent().unwrap().join("absent/database.sqlite");
        let failure = call(absent.to_str().unwrap(), &json!({"version":1,"op":"list"}));
        assert_eq!(failure["ok"], false);
        assert!(
            failure["error"]
                .as_str()
                .unwrap()
                .contains("unable to open")
        );
    }
}
