package ro.trom.porumbel

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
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
        val d = i?.dataString ?: return
        i.data = null // handled once: a rotation must not ask again
        val p = Logic.parsePair(d)
        if (p == null) { info.setText(R.string.bad_link); return }
        confirmPair(p)
    }

    /**
     * A porumbel://pair link can be opened by any web page or app, and pairing decides where every new photo goes:
     * nothing is saved until the user has seen the destination and agreed.
     */
    private fun confirmPair(p: Pairing) {
        val where = if (p.host.isEmpty()) getString(R.string.pair_auto) else "${p.host}:${p.port}"
        val msg = StringBuilder(getString(R.string.pair_ask, where))
        if (!Logic.isLocalHost(p.host)) msg.append("\n\n").append(getString(R.string.pair_remote))
        if (store.paired) msg.append("\n\n").append(getString(R.string.pair_replace))
        AlertDialog.Builder(this)
            .setTitle(R.string.pair_title)
            .setMessage(msg)
            .setPositiveButton(R.string.pair_yes) { _, _ -> store.save(p); store.lastId = -1; go() }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    private fun go() {
        val p = if (android.os.Build.VERSION.SDK_INT >= 33)
            arrayOf(Manifest.permission.READ_MEDIA_IMAGES, Manifest.permission.POST_NOTIFICATIONS)
        else arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE)
        requestPermissions(p, 1)
    }

    override fun onRequestPermissionsResult(c: Int, p: Array<out String>, r: IntArray) {
        val photos = p.indices.firstOrNull { p[it] == Manifest.permission.READ_MEDIA_IMAGES || p[it] == Manifest.permission.READ_EXTERNAL_STORAGE }
        if (photos != null && r.getOrNull(photos) != android.content.pm.PackageManager.PERMISSION_GRANTED) {
            info.setText(R.string.need_photos); return
        }
        if (store.paired) startForegroundService(Intent(this, SyncService::class.java))
        refresh()
    }

    override fun onResume() { super.onResume(); refresh() }

    private fun refresh() {
        info.text = if (store.paired) getString(R.string.paired, store.status) else getString(R.string.not_paired)
    }
}
