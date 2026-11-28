package ro.trom.porumbel

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var info: TextView
    private lateinit var store: Store

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        store = Store(this)
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(48, 96, 48, 48) }
        info = TextView(this).apply { textSize = 18f }
        val start = Button(this).apply { setText(R.string.start); setOnClickListener { go() } }
        col.addView(info); col.addView(start)
        setContentView(col)
        handle(intent)
    }

    override fun onNewIntent(i: Intent) { super.onNewIntent(i); handle(i) }

    private fun handle(i: Intent?) {
        val d = i?.dataString
        if (d != null) {
            val p = Logic.parsePair(d)
            if (p != null) { store.save(p); store.lastId = -1; go() } else info.setText(R.string.bad_link)
        }
    }

    private fun go() {
        requestPermissions(arrayOf(Manifest.permission.READ_MEDIA_IMAGES, Manifest.permission.POST_NOTIFICATIONS), 1)
    }

    override fun onRequestPermissionsResult(c: Int, p: Array<out String>, r: IntArray) {
        if (store.paired) startForegroundService(Intent(this, SyncService::class.java))
        refresh()
    }

    override fun onResume() { super.onResume(); refresh() }

    private fun refresh() {
        info.text = if (store.paired) getString(R.string.paired, store.status) else getString(R.string.not_paired)
    }
}
