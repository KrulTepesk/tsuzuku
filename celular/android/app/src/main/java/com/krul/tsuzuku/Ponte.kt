package com.krul.tsuzuku

import android.app.Activity
import android.content.ClipData
import android.content.ContentValues
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.Settings
import android.webkit.JavascriptInterface
import androidx.core.content.FileProvider
import java.io.File

/** O que a tela pode pedir ao Android. Arquivos: so os que o proprio app acabou de baixar. */
class Ponte(private val a: MainActivity) {
    companion object {
        fun fora(a: Activity, u: String) {
            // so sites: nada de abrir outro tipo de endereco por aqui
            if (!u.startsWith("https://")) return
            try { a.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) } catch (_: Exception) { }
        }
    }

    private fun nosso(p: String): File? {
        val f = File(p).canonicalFile
        return f.takeIf { it.isFile && it.parentFile == File(a.cacheDir, "tsuzuku/envio").canonicalFile }
    }

    @JavascriptInterface fun medida(): Boolean = a.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered
    @JavascriptInterface fun abrir(u: String) = a.runOnUiThread { fora(a, u) }
    @JavascriptInterface fun escanear() = a.runOnUiThread { a.startActivityForResult(Intent(a, Leitor::class.java), 7) }
    @JavascriptInterface fun versao(): String = a.versao()
    @JavascriptInterface fun nome(): String = Settings.Global.getString(a.contentResolver, "device_name")?.takeIf { it.isNotBlank() } ?: "${Build.MANUFACTURER} ${Build.MODEL}"
    @JavascriptInterface fun cor(c: String, claro: Boolean) = a.runOnUiThread { a.cor(c, claro) }
    @JavascriptInterface fun gira(x: Boolean) = a.runOnUiThread { a.gira(x) }
    /** Lendo, a tela nao apaga sozinha. */
    @JavascriptInterface fun acesa(x: Boolean) = a.runOnUiThread {
        val f = android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
        if (x) a.window.addFlags(f) else a.window.clearFlags(f)
    }
    @JavascriptInterface fun sair() = a.runOnUiThread { a.moveTaskToBack(true) }
    @JavascriptInterface fun atualizar() = a.runOnUiThread { Atualiza.procura(a, true) }

    @JavascriptInterface fun enviar(p: String, x: String) = a.runOnUiThread {
        val f = nosso(p) ?: return@runOnUiThread
        val u = FileProvider.getUriForFile(a, "com.krul.tsuzuku.arquivos", f)
        val i = Intent(Intent.ACTION_SEND).setType("video/mp4").putExtra(Intent.EXTRA_STREAM, u).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        i.clipData = ClipData.newRawUri("", u)
        a.startActivity(Intent.createChooser(i, "Enviar clipe"))
    }

    /** Copia para a galeria, no album Tsuzuku. Devolve o erro, ou nada se deu certo. */
    @JavascriptInterface fun salvar(p: String, x: String): String {
        val f = nosso(p) ?: return "Não achei o vídeo baixado."
        val r = a.contentResolver
        val v = ContentValues().apply {
            put(MediaStore.Video.Media.DISPLAY_NAME, f.name)
            put(MediaStore.Video.Media.MIME_TYPE, "video/mp4")
            put(MediaStore.Video.Media.RELATIVE_PATH, Environment.DIRECTORY_MOVIES + "/Tsuzuku")
            put(MediaStore.Video.Media.IS_PENDING, 1)
        }
        val u = r.insert(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, v) ?: return "O celular não deixou salvar."
        return try {
            r.openOutputStream(u)!!.use { o -> f.inputStream().use { it.copyTo(o) } }
            r.update(u, ContentValues().apply { put(MediaStore.Video.Media.IS_PENDING, 0) }, null, null)
            f.delete()
            ""
        } catch (_: Exception) { r.delete(u, null, null); "Faltou espaço no celular." }
    }
}
