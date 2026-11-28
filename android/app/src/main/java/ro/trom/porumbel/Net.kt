package ro.trom.porumbel

import android.content.Context
import android.net.wifi.WifiManager
import java.io.InputStream
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.HttpURLConnection
import java.net.InetSocketAddress
import java.net.URL

object Net {
    /** Listens for the computer's UDP beacon (port 8751); returns "host:port" for the paired id. */
    fun discover(ctx: Context, id: String, timeoutMs: Int = 6000): Pair<String, Int>? {
        val wm = ctx.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        val lock = wm.createMulticastLock("porumbel").apply { setReferenceCounted(false); acquire() }
        try {
            DatagramSocket(null).use { s ->
                s.reuseAddress = true
                s.bind(InetSocketAddress(8751))
                val end = System.currentTimeMillis() + timeoutMs
                val buf = ByteArray(256)
                while (true) {
                    val left = (end - System.currentTimeMillis()).toInt()
                    if (left <= 0) return null
                    s.soTimeout = left
                    val pk = DatagramPacket(buf, buf.size)
                    try { s.receive(pk) } catch (e: java.net.SocketTimeoutException) { return null }
                    val b = Logic.parseBeacon(String(pk.data, 0, pk.length)) ?: continue
                    if (b.first == id) return Pair(pk.address.hostAddress ?: continue, b.second)
                }
            }
        } catch (e: Exception) { return null } finally { lock.release() }
    }

    /** Does the server at host:port really know our token? Asked before any secret leaves the phone. */
    fun genuine(host: String, port: Int, id: String, token: String): Boolean {
        val nonce = java.security.SecureRandom().let { r -> ByteArray(16).also { r.nextBytes(it) } }
            .joinToString("") { "%02x".format(it) }
        return try {
            val c = URL("http://$host:$port/api/proof?n=$nonce").openConnection() as HttpURLConnection
            try {
                c.connectTimeout = 3000; c.readTimeout = 3000
                c.responseCode == 200 && Logic.sameText(c.inputStream.bufferedReader().readText().trim(), Logic.proof(token, id, nonce))
            } finally { c.disconnect() }
        } catch (e: Exception) { false }
    }

    /** 201 = stored, 204 = duplicate (both count as done). */
    fun put(host: String, port: Int, token: String, name: String, size: Long, body: InputStream): Int {
        val c = URL("http://$host:$port/api/upload/${Logic.encodeName(name)}").openConnection() as HttpURLConnection
        try {
            c.requestMethod = "PUT"; c.doOutput = true; c.connectTimeout = 4000; c.readTimeout = 60000
            c.setRequestProperty("X-Porumbel-Token", token)
            if (size > 0) c.setFixedLengthStreamingMode(size) else c.setChunkedStreamingMode(0)
            c.outputStream.use { o -> body.copyTo(o) }
            return c.responseCode
        } finally { c.disconnect() }
    }
}
