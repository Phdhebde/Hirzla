package app.hirzla.mobile

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock

/**
 * Where the camera sends the QR code of a TOTP (ADR 0106 § 1). It has no screen: it hands the
 * address to `TotpBridge`, brings Hirzla to the front **without** the address, and goes.
 *
 * Not `MainActivity`: the system keeps the intent that opened a task, data included, as long as
 * the task is among the recent applications, and saves it to find it again after a restart. The
 * address holds the key. This activity is excluded from the recent applications, keeps no
 * history and is never saved (`persistNever`).
 *
 * Nothing of the intent but its action and its data is read.
 */
class TotpActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val received = intent
    intent = Intent()
    if (savedInstanceState == null && received?.action == Intent.ACTION_VIEW &&
      TotpBridge.offer(received.dataString, SystemClock.elapsedRealtime())
    ) {
      // Taken at once when Hirzla shows; forgotten here if it never does.
      Handler(Looper.getMainLooper()).postDelayed(
        { TotpBridge.expire(SystemClock.elapsedRealtime()) },
        TotpBridge.LIFETIME_MS,
      )
    }
    startActivity(Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    finishAndRemoveTask()
  }
}
