package com.krul.tsuzuku

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.content.pm.ActivityInfo
import android.graphics.Color
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.webkit.ConsoleMessage
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import kotlin.concurrent.thread

class MainActivity : Activity() {
    lateinit var tela: WebView
    private lateinit var raiz: FrameLayout
    private var casa = ""
    private var cheia: View? = null
    private val mao = Handler(Looper.getMainLooper())
    private val dorme = Runnable { Nucleo.dorme() }
    private var rede: ConnectivityManager.NetworkCallback? = null

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        raiz = FrameLayout(this).apply { setBackgroundColor(Color.parseColor("#191B22")) }
        setContentView(raiz)
        ViewCompat.setOnApplyWindowInsetsListener(raiz) { v, i ->
            val m = if (cheia != null) androidx.core.graphics.Insets.NONE else i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            v.setPadding(m.left, m.top, m.right, m.bottom)
            WindowInsetsCompat.CONSUMED
        }
        abre()
        val cm = getSystemService(ConnectivityManager::class.java)
        rede = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(n: Network) { if (casa.isNotEmpty()) Nucleo.rede() }
            override fun onLinkPropertiesChanged(n: Network, p: LinkProperties) { if (casa.isNotEmpty()) Nucleo.rede() }
        }.also { cm.registerDefaultNetworkCallback(it) }
        mao.postDelayed({ Atualiza.procura(this, false) }, 8000)
    }

    @SuppressLint("SetJavaScriptEnabled", "AddJavascriptInterface")
    private fun abre() {
        raiz.removeAllViews()
        tela = WebView(this)
        raiz.addView(tela, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        tela.setBackgroundColor(Color.TRANSPARENT)
        tela.settings.apply {
            javaScriptEnabled = true
            mediaPlaybackRequiresUserGesture = false
            allowFileAccess = false
            allowContentAccess = false
            textZoom = 100
            setSupportMultipleWindows(false)
        }
        if (0 != applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE) WebView.setWebContentsDebuggingEnabled(true)
        tela.addJavascriptInterface(Ponte(this), "Ponte")
        tela.webViewClient = object : WebViewClient() {
            // a tela nunca sai do proprio app: qualquer outro endereco abre fora
            override fun shouldOverrideUrlLoading(v: WebView, r: WebResourceRequest): Boolean {
                if (r.url.toString().startsWith(casa)) return false
                Ponte.fora(this@MainActivity, r.url.toString())
                return true
            }
            override fun onRenderProcessGone(v: WebView, d: RenderProcessGoneDetail): Boolean { v.destroy(); abre(); return true }
        }
        tela.webChromeClient = object : WebChromeClient() {
            override fun onShowCustomView(v: View, c: CustomViewCallback) {
                cheia = v
                raiz.addView(v, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
                barras(false)
            }
            override fun onHideCustomView() {
                cheia?.let { raiz.removeView(it) }
                cheia = null
                barras(true)
                requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            }
            override fun onConsoleMessage(m: ConsoleMessage): Boolean {
                if (m.messageLevel() == ConsoleMessage.MessageLevel.ERROR) android.util.Log.e("Tsuzuku", "${m.message()} (${m.lineNumber()})")
                return true
            }
        }
        thread {
            val u = try {
                Nucleo.liga(applicationContext, "$filesDir/tsuzuku", "$cacheDir/tsuzuku", Chave.pega(this), versao())
            } catch (e: Throwable) { android.util.Log.e("Tsuzuku", "nucleo", e); "" }
            runOnUiThread {
                casa = u
                if (u.isEmpty()) raiz.addView(TextView(this).apply { text = "O Tsuzuku não conseguiu abrir. Feche e abra de novo. Se continuar, reinstale o app."; setTextColor(Color.WHITE); textSize = 18f; setPadding(60, 200, 60, 0) })
                else tela.loadUrl(u)
            }
        }
    }

    fun versao(): String = packageManager.getPackageInfo(packageName, 0).versionName ?: "?"

    private fun barras(mostra: Boolean) {
        window.insetsControllerCompat().let {
            if (mostra) it.show(WindowInsetsCompat.Type.systemBars())
            else { it.systemBarsBehavior = androidx.core.view.WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE; it.hide(WindowInsetsCompat.Type.systemBars()) }
        }
        raiz.requestApplyInsets()
    }
    private fun android.view.Window.insetsControllerCompat() = WindowCompat.getInsetsController(this, decorView)

    fun cor(c: String, claro: Boolean) {
        try { raiz.setBackgroundColor(Color.parseColor(c)) } catch (_: Exception) { return }
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        window.insetsControllerCompat().apply { isAppearanceLightStatusBars = claro; isAppearanceLightNavigationBars = claro }
    }

    fun gira(x: Boolean) { requestedOrientation = if (x) ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE else ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED }

    fun js(s: String) = tela.evaluateJavascript(s, null)

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (casa.isEmpty()) { @Suppress("DEPRECATION") super.onBackPressed(); return }
        js("window.voltar&&voltar()")
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(q: Int, r: Int, d: Intent?) {
        if (q != 7) return
        val t = d?.getStringExtra("t")
        if (r == RESULT_OK && t != null) js("foiLido(${org.json.JSONObject.quote(t)})")
        else d?.getStringExtra("erro")?.let { js("erroLer(${org.json.JSONObject.quote(it)})") }
    }

    override fun onStart() { super.onStart(); mao.removeCallbacks(dorme) }
    override fun onPause() { super.onPause(); tela.onPause() }
    override fun onResume() { super.onResume(); tela.onResume() }
    // fora da tela por um minuto: solta a conexao, para nao gastar bateria
    override fun onStop() { super.onStop(); if (casa.isNotEmpty()) mao.postDelayed(dorme, 60_000) }
    override fun onDestroy() {
        rede?.let { getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(it) }
        tela.destroy()
        super.onDestroy()
    }
}
