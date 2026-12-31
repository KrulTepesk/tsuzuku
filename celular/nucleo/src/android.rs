//! A ponte com o Kotlin.
use crate::cliente::{Cel, Config};
use jni::objects::{JByteArray, JClass, JObject, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::sync::{Arc, OnceLock};

static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
static CEL: OnceLock<(Arc<Cel>, String)> = OnceLock::new();

/// Liga tudo e devolve o endereco da tela. Chamar de novo devolve o mesmo.
#[no_mangle]
pub extern "system" fn Java_com_krul_tsuzuku_Nucleo_liga(mut env: JNIEnv, _: JClass, ctx: JObject, pasta: JString, cache: JString, chave: JByteArray, versao: JString) -> jstring {
    let mut t = |x: &JString| -> String { env.get_string(x).map(Into::into).unwrap_or_default() };
    let (pasta, cache, versao) = (t(&pasta), t(&cache), t(&versao));
    let chave = env.convert_byte_array(&chave).ok().and_then(|b| <[u8; 32]>::try_from(b).ok());
    let r = match (CEL.get(), chave) {
        (Some((_, u)), _) => u.clone(),
        (_, None) => String::new(),
        (None, Some(chave)) => {
            if let (Ok(vm), Ok(g)) = (env.get_java_vm(), env.new_global_ref(&ctx)) {
                // o contexto do app vale ate o fim do processo
                unsafe { iroh::dns::install_android_jni_context(vm.get_java_vm_pointer() as _, g.as_obj().as_raw() as _) };
                std::mem::forget(g);
            }
            let rt = RT.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("sem runtime"));
            let c = Cel::novo(Config { pasta: pasta.into(), cache: cache.into(), chave, versao });
            match rt.block_on(crate::abre(c.clone(), 0)) {
                Ok(u) => CEL.get_or_init(|| (c, u)).1.clone(),
                Err(_) => String::new(),
            }
        }
    };
    env.new_string(r).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_krul_tsuzuku_Nucleo_dorme(_: JNIEnv, _: JClass) {
    if let (Some(rt), Some((c, _))) = (RT.get(), CEL.get()) {
        let c = c.clone();
        rt.spawn(async move { c.dorme().await });
    }
}

#[no_mangle]
pub extern "system" fn Java_com_krul_tsuzuku_Nucleo_rede(_: JNIEnv, _: JClass) {
    if let (Some(rt), Some((c, _))) = (RT.get(), CEL.get()) {
        let c = c.clone();
        rt.spawn(async move { c.rede().await });
    }
}
