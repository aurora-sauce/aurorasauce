// 📌 生成コード: src/asl/__init__.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init_init() {
    g_set("init.PackageNotFoundError", py_attr(&py_module_of("importlib.metadata"), "PackageNotFoundError"));
    g_set("init.version", py_attr(&py_module_of("importlib.metadata"), "version"));
    let t2_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    g_set("init.__version__", py_call_no_kw(&py_load_global(&g_get("init.version"), "version"), &[v_str("aurora-sauce-language")]));
}));
    match t2_result {
        Ok(()) => {}
        Err(t3_exc) => {
            let t3_exc = match t3_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t4_matched = false;
            if !t4_matched && py_exc_matches(&t3_exc, &py_load_global(&g_get("init.PackageNotFoundError"), "PackageNotFoundError")) {
                t4_matched = true;
                py_current_exc_push(t3_exc.clone());
                let t5_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    g_set("init.__version__", v_str("2.71.0"));
}));
                py_current_exc_pop();
                if let Err(payload) = t5_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t4_matched {
                py_raise_value(t3_exc);
            }
        }
    }
    g_set("init.__all__", v_list(vec![v_str("__version__")]));
}
