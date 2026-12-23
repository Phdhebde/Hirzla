package app.hirzla.mobile

import android.content.Intent
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.enableEdgeToEdge

/**
 * The interface (ADR 0080 § 8): Tauri's web view. No screenshot, no preview in the recent
 * applications, no projection (FLAG_SECURE, § 7). It starts no core by itself: the
 * application's Rust code asks for the core of the vault it needs, through `HirzlaPlugin`
 * (docs/api-locale.md § 25.13).
 *
 * It also receives the invitation link another application opens (ADR 0098), and only hands
 * it to `InvitationBridge`: nothing of the intent but its data is read.
 */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // Before the web view starts, so that its first screen finds the link. Neither a restored
    // activity nor one reopened from the recent applications brings an old link back.
    if (savedInstanceState == null) receive(intent)
    super.onCreate(savedInstanceState)
    window.setFlags(WindowManager.LayoutParams.FLAG_SECURE, WindowManager.LayoutParams.FLAG_SECURE)
  }

  override fun onNewIntent(intent: Intent) {
    receive(intent)
    super.onNewIntent(intent)
  }

  private fun receive(intent: Intent?) {
    if (intent?.action != Intent.ACTION_VIEW) return
    if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return
    InvitationBridge.offer(intent.dataString)
  }
}
