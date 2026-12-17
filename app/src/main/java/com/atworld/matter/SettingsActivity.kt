package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class SettingsActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)

        findViewById<TextView?>(R.id.btnBack)?.setOnClickListener {
            finish()
        }

        findViewById<TextView>(R.id.rowAccount).setOnClickListener {
            startActivity(Intent(this, AccountActivity::class.java))
        }

        findViewById<TextView>(R.id.rowNotifications).setOnClickListener {
            startActivity(Intent(this, NotificationsActivity::class.java))
        }

        val rows = listOf(
            R.id.rowPrivacy to "Privacy",
            R.id.rowChats to "Chats",
            R.id.rowStorage to "Storage and data",
            R.id.rowHelp to "Help"
        )

        for ((id, title) in rows) {
            findViewById<TextView?>(id)?.setOnClickListener {
                Toast.makeText(this, title, Toast.LENGTH_SHORT).show()
            }
        }
    }
}
