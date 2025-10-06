use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize, Debug)]
pub struct MultiplyResult {
    pub result: i32,
    pub message: String,
}

/// Función principal que multiplica un número por 2 y devuelve el resultado con un mensaje
pub fn multiply_by_two(number: i32) -> MultiplyResult {
    let result = number * 2;
    let message = format!("El resultado es {}, gracias!", result);
    
    MultiplyResult {
        result,
        message,
    }
}

// Exposición para WebAssembly
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn multiply_by_two_wasm(number: i32) -> String {
    let result = multiply_by_two(number);
    serde_json::to_string(&result).unwrap_or_else(|_| "Error serializando resultado".to_string())
}

// Exposición para Android (JNI)
#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::{JClass, JString};
#[cfg(target_os = "android")]
use jni::sys::jstring;

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_poke_sdk_PokeSDK_multiplyByTwo(
    env: JNIEnv,
    _class: JClass,
    number: jint,
) -> JString {
    let result = multiply_by_two(number);
    let message = env.new_string(&result.message).expect("Error creando string JNI");
    message.into_inner()
}

// Exposición para iOS (C interop)
#[cfg(target_os = "ios")]
use std::ffi::{CStr, CString};
#[cfg(target_os = "ios")]
use std::os::raw::c_char;

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn multiply_by_two_ios(number: i32) -> *mut c_char {
    let result = multiply_by_two(number);
    CString::new(result.message).unwrap().into_raw()
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn free_string(s: *mut c_char) {
    unsafe {
        if !s.is_null() {
            CString::from_raw(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiply_by_two() {
        let result = multiply_by_two(5);
        assert_eq!(result.result, 10);
        assert_eq!(result.message, "El resultado es 10, gracias!");
    }

    #[test]
    fn test_multiply_by_two_zero() {
        let result = multiply_by_two(0);
        assert_eq!(result.result, 0);
        assert_eq!(result.message, "El resultado es 0, gracias!");
    }

    #[test]
    fn test_multiply_by_two_negative() {
        let result = multiply_by_two(-3);
        assert_eq!(result.result, -6);
        assert_eq!(result.message, "El resultado es -6, gracias!");
    }
}
