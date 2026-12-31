package com.krul.tsuzuku

import android.app.Activity
import android.app.AlertDialog
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.widget.Toast
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlin.concurrent.thread

/** O mesmo versao.json do PC. Baixa o APK do GitHub, confere e pede para o Android instalar. */
object Atualiza {
    private const val API = "https://api.github.com/repos/KrulTepesk/tsuzuku/contents/versao.json?ref=main"
    private const val CRU = "https://raw.githubusercontent.com/KrulTepesk/tsuzuku/main/versao.json"
    private val DE = listOf("https://github.com/KrulTepesk/tsuzuku/releases/download/", "https://github.com/KrulTepesk/the-gaming/releases/download/")
    @Volatile private var indo = false

    private fun pega(u: String, tipo: String? = null, aviso: ((Int) -> Unit)? = null): ByteArray {
        var alvo = URL(u)
        repeat(6) {
            require(alvo.protocol == "https") { "endereço sem segurança" }
            val c = alvo.openConnection() as HttpURLConnection
            c.instanceFollowRedirects = false
            c.connectTimeout = 15000; c.readTimeout = 60000
            c.setRequestProperty("User-Agent", "Tsuzuku-Android")
            tipo?.let { c.setRequestProperty("Accept", it) }
            try {
                if (c.responseCode in 300..399) { alvo = URL(alvo, c.getHeaderField("Location") ?: throw Exception("sem destino")); return@repeat }
                if (c.responseCode != 200) throw Exception("HTTP ${c.responseCode}")
                val t = c.contentLength
                val o = java.io.ByteArrayOutputStream()
                c.inputStream.use { s -> val b = ByteArray(65536); while (true) { val n = s.read(b); if (n < 0) break; o.write(b, 0, n); if (t > 0) aviso?.invoke((o.size() * 100L / t).toInt()) } }
                return o.toByteArray()
            } finally { c.disconnect() }
        }
        throw Exception("muitos desvios")
    }

    fun procura(a: Activity, pediu: Boolean) {
        if (indo) return
        val p = a.getSharedPreferences("att", Context.MODE_PRIVATE)
        if (!pediu && System.currentTimeMillis() - p.getLong("vi", 0) < 6 * 3600_000L) return
        indo = true
        thread(isDaemon = true) {
            try {
                val j = JSONObject(String(try { pega(API, "application/vnd.github.raw") } catch (_: Exception) { pega(CRU) }))
                p.edit().putLong("vi", System.currentTimeMillis()).apply()
                val n = j.optJSONObject("android")
                val tem = n != null && n.optLong("codigo") > a.packageManager.getPackageInfo(a.packageName, 0).longVersionCode && DE.any { n.optString("url").startsWith(it) }
                a.runOnUiThread {
                    if (a.isFinishing) return@runOnUiThread
                    if (tem) pergunta(a, j.optString("versao"), n!!.optString("url"), n.optString("sha256"))
                    else if (pediu) Toast.makeText(a, "Você já está na versão mais nova.", Toast.LENGTH_LONG).show()
                }
            } catch (_: Exception) {
                if (pediu) a.runOnUiThread { Toast.makeText(a, "Não consegui falar com o GitHub. Tente de novo.", Toast.LENGTH_LONG).show() }
            } finally { indo = false }
        }
    }

    private fun pergunta(a: Activity, v: String, u: String, sha: String) {
        AlertDialog.Builder(a).setTitle("Tsuzuku $v").setMessage("Saiu uma versão nova do app do celular. Atualizar agora?")
            .setPositiveButton("Atualizar") { _, _ ->
                if (!a.packageManager.canRequestPackageInstalls()) {
                    Toast.makeText(a, "Libere o Tsuzuku para instalar e toque em Atualizar de novo.", Toast.LENGTH_LONG).show()
                    a.startActivity(Intent(android.provider.Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${a.packageName}")))
                } else baixa(a, u, sha)
            }.setNegativeButton("Agora não", null).show()
    }

    private fun baixa(a: Activity, u: String, sha: String) {
        val d = AlertDialog.Builder(a).setTitle("Atualizando").setMessage("Baixando…").setCancelable(false).show()
        thread(isDaemon = true) {
            try {
                val b = pega(u) { n -> a.runOnUiThread { d.setMessage("Baixando… $n%") } }
                val h = MessageDigest.getInstance("SHA-256").digest(b).joinToString("") { "%02x".format(it) }
                if (!h.equals(sha.trim(), true)) throw Exception("o arquivo veio diferente do publicado")
                val f = File(a.cacheDir, "novo.apk").apply { writeBytes(b) }
                val pi = a.packageManager.packageInstaller
                val id = pi.createSession(PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply { setAppPackageName(a.packageName) })
                pi.openSession(id).use { s ->
                    s.openWrite("tsuzuku.apk", 0, f.length()).use { o -> f.inputStream().use { it.copyTo(o) }; s.fsync(o) }
                    s.commit(PendingIntent.getBroadcast(a, id, Intent(a, Instalado::class.java), PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)).intentSender)
                }
                f.delete()
                a.runOnUiThread { d.dismiss() }
            } catch (e: Exception) {
                a.runOnUiThread { d.dismiss(); Toast.makeText(a, "Não atualizou: ${e.message}", Toast.LENGTH_LONG).show() }
            }
        }
    }
}

/** A resposta do instalador do Android: abre a confirmacao ou diz o que houve. */
class Instalado : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        when (i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                val x = if (Build.VERSION.SDK_INT >= 33) i.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java) else @Suppress("DEPRECATION") i.getParcelableExtra(Intent.EXTRA_INTENT)
                x?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)?.let { try { c.startActivity(it) } catch (_: Exception) { } }
            }
            PackageInstaller.STATUS_SUCCESS -> { }
            else -> Toast.makeText(c, "Atualização não instalada: ${i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "cancelada"}", Toast.LENGTH_LONG).show()
        }
    }
}
