package com.krul.tsuzuku

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** A identidade deste celular. Fica trancada com uma chave que so existe dentro deste aparelho. */
object Chave {
    private const val NOME = "tsuzuku"

    private fun cofre(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getKey(NOME, null) as? SecretKey)?.let { return it }
        val g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        g.init(KeyGenParameterSpec.Builder(NOME, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
        return g.generateKey()
    }

    fun pega(ctx: Context): ByteArray {
        val p = ctx.getSharedPreferences("chave", Context.MODE_PRIVATE)
        p.getString("k", null)?.let { s ->
            try {
                val b = Base64.decode(s, Base64.NO_WRAP)
                val c = Cipher.getInstance("AES/GCM/NoPadding")
                c.init(Cipher.DECRYPT_MODE, cofre(), GCMParameterSpec(128, b, 0, 12))
                return c.doFinal(b, 12, b.size - 12)
            } catch (_: Exception) { /* o cofre mudou: vira um celular novo e a pessoa entra de novo */ }
        }
        val k = ByteArray(32).also { SecureRandom().nextBytes(it) }
        val c = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.ENCRYPT_MODE, cofre()) }
        p.edit().putString("k", Base64.encodeToString(c.iv + c.doFinal(k), Base64.NO_WRAP)).commit()
        return k
    }
}
