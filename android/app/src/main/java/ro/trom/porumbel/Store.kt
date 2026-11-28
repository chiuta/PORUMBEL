package ro.trom.porumbel

import android.content.Context

class Store(ctx: Context) {
    private val sp = ctx.getSharedPreferences("porumbel", Context.MODE_PRIVATE)
    var id: String get() = sp.getString("id", "") ?: ""; set(v) = sp.edit().putString("id", v).apply()
    var host: String get() = sp.getString("host", "") ?: ""; set(v) = sp.edit().putString("host", v).apply()
    var port: Int get() = sp.getInt("port", 8750); set(v) = sp.edit().putInt("port", v).apply()
    var token: String get() = sp.getString("token", "") ?: ""; set(v) = sp.edit().putString("token", v).apply()
    var lastId: Long get() = sp.getLong("last", -1); set(v) = sp.edit().putLong("last", v).apply()
    var status: String get() = sp.getString("status", "") ?: ""; set(v) = sp.edit().putString("status", v).apply()
    val paired get() = id.isNotEmpty() && token.isNotEmpty()
    fun save(p: Pairing) { id = p.id; host = p.host; port = p.port; token = p.token }
}
