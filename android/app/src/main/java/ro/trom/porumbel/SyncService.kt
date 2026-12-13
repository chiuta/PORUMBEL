package ro.trom.porumbel

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.ContentUris
import android.content.Intent
import android.database.ContentObserver
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.provider.MediaStore
import kotlin.concurrent.thread

/** Foreground service: watches MediaStore, uploads every new photo, retries when the computer is unreachable. */
class SyncService : Service() {
    private lateinit var store: Store
    private lateinit var ht: HandlerThread
    @Volatile private var busy = false
    @Volatile private var retry = false
    private var again = false

    override fun onBind(i: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        store = Store(this)
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel("sync", getString(R.string.app_name), NotificationManager.IMPORTANCE_LOW))
        startForeground(1, note(getString(R.string.waiting)))
        ht = HandlerThread("porumbel-obs").also { it.start() }
        val h = Handler(ht.looper)
        contentResolver.registerContentObserver(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, true, object : ContentObserver(h) {
            override fun onChange(selfChange: Boolean) { kick() }
        })
        if (store.lastId < 0) store.lastId = newestId()
        kick()
    }

    override fun onStartCommand(i: Intent?, f: Int, s: Int): Int { kick(); return START_STICKY }

    override fun onDestroy() { ht.quit(); super.onDestroy() }

    private fun note(text: String): Notification =
        Notification.Builder(this, "sync").setSmallIcon(android.R.drawable.stat_sys_upload).setContentTitle(getString(R.string.app_name)).setContentText(text).setOngoing(true).build()

    private fun show(text: String) {
        store.status = text
        getSystemService(NotificationManager::class.java).notify(1, note(text))
    }

    private fun newestId(): Long {
        contentResolver.query(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, arrayOf(MediaStore.Images.Media._ID), null, null, "${MediaStore.Images.Media._ID} DESC")?.use {
            if (it.moveToFirst()) return it.getLong(0)
        }
        return 0
    }

    private fun kick() {
        synchronized(this) { if (busy) { again = true; return }; busy = true }
        thread {
            try {
                do {
                    again = false; retry = false
                    try { pass() } catch (e: SecurityException) { show(getString(R.string.need_photos)) }
                    if (again) Thread.sleep(500)
                } while (again)
            } finally { busy = false }
            // computer was unreachable: look again in a minute (photos taken while it was off)
            if (retry) Handler(mainLooper).postDelayed({ kick() }, 60_000)
        }
    }

    private fun pass() {
        if (!store.paired) { show(getString(R.string.not_paired)); return }
        // A fresh pairing resets lastId to -1 while this service may already be running: start from the newest
        // photo (as onCreate does), otherwise "_ID > -1" would upload the whole gallery to the newly paired computer.
        if (store.lastId < 0) store.lastId = newestId()
        val rows = ArrayList<Triple<Long, String, Long>>()
        contentResolver.query(
            MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
            arrayOf(MediaStore.Images.Media._ID, MediaStore.Images.Media.DISPLAY_NAME, MediaStore.Images.Media.SIZE),
            "${MediaStore.Images.Media._ID} > ? AND ${MediaStore.Images.Media.IS_PENDING} = 0", arrayOf(store.lastId.toString()), "${MediaStore.Images.Media._ID} ASC"
        )?.use { while (it.moveToNext()) rows.add(Triple(it.getLong(0), it.getString(1) ?: "", it.getLong(2))) }
        if (rows.isEmpty()) { show(getString(R.string.waiting)); return }
        var sent = 0
        for ((id, name, size) in rows) {
            if (!Logic.isPhoto(name)) { store.lastId = id; continue }
            val uri = ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, id)
            var done = false
            for (attempt in 0..1) {
                val target = target(attempt == 1) ?: continue
                if (!Net.genuine(target.first, target.second, store.id, store.token)) { store.host = ""; continue }
                try {
                    val code = contentResolver.openInputStream(uri)!!.use { Net.put(target.first, target.second, store.token, name, size, it) }
                    if (code == 201 || code == 204) { done = true; break }
                    if (code == 401 || code == 403) { show(getString(R.string.bad_token)); return }
                    if (code in 400..499) { done = true; break } // rejected for good (not an image): do not loop forever
                } catch (e: Exception) { /* network: try discovery next */ }
            }
            if (!done) { show(getString(R.string.offline)); retry = true; return }
            store.lastId = id; sent++
            show(getString(R.string.sent, sent))
        }
    }

    private fun target(rediscover: Boolean): Pair<String, Int>? {
        if (!rediscover && store.host.isNotEmpty()) return Pair(store.host, store.port)
        val f = Net.discover(this, store.id) ?: return null
        store.host = f.first; store.port = f.second
        return f
    }
}
