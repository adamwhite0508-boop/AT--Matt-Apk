package com.atworld.matter

import android.os.Bundle
import android.widget.Switch
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class NotificationsActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_notifications)

        val prefs = getSharedPreferences("notifications", MODE_PRIVATE)

        val switches = listOf(
            R.id.swMessage to "message",
            R.id.swGroup to "group",
            R.id.swSound to "sound",
            R.id.swVibration to "vibration",
            R.id.swCall to "call"
        )

        for ((id, key) in switches) {
            val sw = findViewById<Switch>(id)
            sw.isChecked = prefs.getBoolean(key, true)
            sw.setOnCheckedChangeListener { _, isChecked ->
                prefs.edit().putBoolean(key, isChecked).apply()
                val status = if (isChecked) "ON" else "OFF"
                Toast.makeText(this, "${sw.text} : $status", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
