package com.zo7al.code

import android.content.res.Configuration
import android.os.Bundle
import android.view.View
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // asked last, when the page has nowhere to go back to: the app steps aside and stays paired instead of ending
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() { moveTaskToBack(true) }
    })
    super.onCreate(savedInstanceState)
    // the page keeps clear of the phone's bars, its camera and the keyboard
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { v, all ->
      val r = all.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(r.left, r.top, r.right, r.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  /** Day and night change without a restart, so what is behind the phone's bars changes here. */
  override fun onConfigurationChanged(now: Configuration) {
    super.onConfigurationChanged(now)
    window.setBackgroundDrawableResource(R.color.page)
    enableEdgeToEdge()
  }
}
