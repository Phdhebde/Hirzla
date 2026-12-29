package app.hirzla.mobile

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.IBinder

/**
 * Gives the running cores the priority of the interface while it is on screen (ADR 0080,
 * validation decision 7). A service only started runs in the background group, on the small
 * processors alone: opening a vault with shared lockers then takes several times longer.
 *
 * The cores stay **started**: the binding neither creates one (no `BIND_AUTO_CREATE`) nor
 * keeps one once the interface leaves the screen, and undoing it stops nothing. A password
 * copied to another application does not lock the vault. Nothing goes through the binding.
 *
 * Main thread only.
 */
class CorePriority(context: Context) {
  private val app = context.applicationContext
  private val bound = HashMap<Class<out CoreService>, ServiceConnection>()
  private val started = LinkedHashSet<Class<out CoreService>>()
  private var visible = true

  /** The core of `service` was just asked to start. */
  fun started(service: Class<out CoreService>) {
    started.add(service)
    if (!visible) return
    // A binding made to a process since gone does not follow the new one.
    unbind(service)
    bind(service)
  }

  /** The interface is on screen again. */
  fun shown() {
    visible = true
    started.forEach { if (it !in bound) bind(it) }
  }

  /** The interface left the screen: the cores go back to the priority of a started service. */
  fun hidden() {
    visible = false
    bound.keys.toList().forEach(::unbind)
  }

  private fun bind(service: Class<out CoreService>) {
    val connection = Connection()
    // Best effort: without it the core only runs slower. Registered whatever is answered,
    // as the system asks to unbind even after a refusal.
    bound[service] = connection
    try {
      app.bindService(Intent(app, service), connection, Context.BIND_IMPORTANT)
    } catch (e: SecurityException) {
      unbind(service)
    }
  }

  private fun unbind(service: Class<out CoreService>) {
    val connection = bound.remove(service) ?: return
    try {
      app.unbindService(connection)
    } catch (e: IllegalArgumentException) {
      // Never registered, or already released by the system.
    }
  }

  private class Connection : ServiceConnection {
    override fun onServiceConnected(name: ComponentName?, service: IBinder?) = Unit

    override fun onServiceDisconnected(name: ComponentName?) = Unit
  }
}
