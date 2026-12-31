package com.krul.tsuzuku

/** O nucleo em Rust: a conexao com o PC e o pequeno servidor que so a tela deste app usa. */
object Nucleo {
    init { System.loadLibrary("tsuzuku_cel") }
    @JvmStatic external fun liga(ctx: android.content.Context, pasta: String, cache: String, chave: ByteArray, versao: String): String
    @JvmStatic external fun dorme()
    @JvmStatic external fun rede()
}
