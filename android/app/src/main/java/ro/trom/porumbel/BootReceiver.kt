package ro.trom.porumbel

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, i: Intent) {
        if (i.action == Intent.ACTION_BOOT_COMPLETED && Store(ctx).paired) {
            try { ctx.startForegroundService(Intent(ctx, SyncService::class.java)) } catch (e: Exception) { }
        }
    }
}
