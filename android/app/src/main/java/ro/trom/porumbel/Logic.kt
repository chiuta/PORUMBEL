package ro.trom.porumbel

import java.net.URLDecoder

/** Pure logic, unit-tested on the JVM. */
data class Pairing(val id: String, val host: String, val port: Int, val token: String)

object Logic {
    /** porumbel://pair?id=..&h=..&p=..&t=.. */
    fun parsePair(uri: String): Pairing? {
        val rest = uri.removePrefix("porumbel://pair")
        if (rest == uri || !rest.startsWith("?")) return null
        val q = HashMap<String, String>()
        for (kv in rest.substring(1).split('&')) {
            val i = kv.indexOf('=')
            if (i <= 0) continue
            q[kv.substring(0, i)] = URLDecoder.decode(kv.substring(i + 1), "UTF-8")
        }
        val port = q["p"]?.toIntOrNull() ?: return null
        val id = q["id"] ?: return null
        val token = q["t"] ?: return null
        if (port !in 1..65535 || id.isEmpty() || token.isEmpty()) return null
        return Pairing(id, q["h"] ?: "", port, token)
    }

    /** Beacon text: "PORUMBEL1 <id> <port>". Returns (id, port) or null. */
    fun parseBeacon(text: String): Pair<String, Int>? {
        val p = text.trim().split(' ')
        if (p.size != 3 || p[0] != "PORUMBEL1") return null
        val port = p[2].toIntOrNull() ?: return null
        if (port !in 1..65535 || p[1].isEmpty()) return null
        return Pair(p[1], port)
    }

    /** Only camera pictures are uploaded. */
    fun isPhoto(name: String): Boolean {
        val n = name.lowercase()
        return !n.startsWith(".") && (n.endsWith(".jpg") || n.endsWith(".jpeg") || n.endsWith(".png") || n.endsWith(".dng") || n.endsWith(".webp"))
    }

    /** What a genuine PORUMBEL server answers to /api/proof?n=<nonce>. */
    fun proof(token: String, id: String, nonce: String): String {
        val mac = javax.crypto.Mac.getInstance("HmacSHA256")
        mac.init(javax.crypto.spec.SecretKeySpec(token.toByteArray(Charsets.UTF_8), "HmacSHA256"))
        return mac.doFinal("porumbel-proof|$id|${nonce.lowercase()}".toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it) }
    }

    fun sameText(a: String, b: String): Boolean =
        java.security.MessageDigest.isEqual(a.toByteArray(), b.toByteArray())

    fun encodeName(name: String): String =
        java.net.URLEncoder.encode(name, "UTF-8").replace("+", "%20")
}
