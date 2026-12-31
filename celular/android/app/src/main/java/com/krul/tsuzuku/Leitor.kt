package com.krul.tsuzuku

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.FrameLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import com.google.zxing.BarcodeFormat
import com.journeyapps.barcodescanner.BarcodeCallback
import com.journeyapps.barcodescanner.BarcodeResult
import com.journeyapps.barcodescanner.BarcodeView
import com.journeyapps.barcodescanner.DefaultDecoderFactory

/** Le o codigo da tela do PC com a camera. A imagem e lida aqui mesmo e nao e guardada. */
class Leitor : Activity() {
    private var cam: BarcodeView? = null

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) mostra() else requestPermissions(arrayOf(Manifest.permission.CAMERA), 1)
    }

    override fun onRequestPermissionsResult(q: Int, p: Array<out String>, r: IntArray) {
        super.onRequestPermissionsResult(q, p, r)
        if (r.firstOrNull() == PackageManager.PERMISSION_GRANTED) { mostra(); cam?.resume() }
        else { setResult(RESULT_CANCELED, Intent().putExtra("erro", "Sem a câmera não dá para ler o código. Libere a câmera para o Tsuzuku nas configurações do Android.")); finish() }
    }

    private fun mostra() {
        val d = resources.displayMetrics.density
        val c = BarcodeView(this).also { cam = it }
        c.decoderFactory = DefaultDecoderFactory(listOf(BarcodeFormat.QR_CODE))
        c.decodeContinuous(object : BarcodeCallback {
            override fun barcodeResult(r: BarcodeResult) {
                val t = r.text ?: return
                if (!t.startsWith("tsuzuku://")) return
                c.pause()
                setResult(RESULT_OK, Intent().putExtra("t", t))
                finish()
            }
        })
        val raiz = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        raiz.addView(c, FrameLayout.LayoutParams(-1, -1))
        raiz.addView(TextView(this).apply {
            text = "Aponte para o código em Ajustes, Celular, no Tsuzuku do PC"
            setTextColor(Color.WHITE); textSize = 18f; gravity = Gravity.CENTER
            setBackgroundColor(0xB3000000.toInt()); setPadding((24 * d).toInt(), (18 * d).toInt(), (24 * d).toInt(), (18 * d).toInt())
        }, FrameLayout.LayoutParams(-1, -2, Gravity.TOP))
        raiz.addView(Button(this).apply { text = "Voltar"; textSize = 17f; setOnClickListener { finish() } }, FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply { bottomMargin = (28 * d).toInt() })
        ViewCompat.setOnApplyWindowInsetsListener(raiz) { v, i -> i.getInsets(WindowInsetsCompat.Type.systemBars()).let { v.setPadding(0, it.top, 0, it.bottom) }; i }
        setContentView(raiz)
    }

    override fun onResume() { super.onResume(); cam?.resume() }
    override fun onPause() { super.onPause(); cam?.pause() }
}
