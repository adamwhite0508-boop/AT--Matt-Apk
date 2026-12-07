package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        supportActionBar?.hide()
        setContentView(R.layout.activity_main)

        // Login wala naam dikhao
        val prefs = getSharedPreferences("AT_PREFS", MODE_PRIVATE)
        val userName = intent.getStringExtra("USER_NAME")
            ?: prefs.getString("USER_NAME", "Guest") ?: "Guest"

        // Agar activity_main me tvUserName hai to naam dikhega
        try {
            findViewById<TextView>(R.id.tvUserName)?.text = "Hi, $userName 👋"
        } catch (e: Exception) { }

        // Logout button - agar hai to kaam karega
        try {
            findViewById<TextView>(R.id.btnLogout)?.setOnClickListener {
                prefs.edit().clear().apply()
                Toast.makeText(this, "Logout ho gaya!", Toast.LENGTH_SHORT).show()
                val i = Intent(this, LoginActivity::class.java)
                startActivity(i)
                finish()
            }
        } catch (e: Exception) { }

        findViewById<LinearLayout>(R.id.chatAdam).setOnClickListener {
            val i = Intent(this, ChatActivity::class.java)
            i.putExtra("NAME", "Adam")
            startActivity(i)
        }
        findViewById<LinearLayout>(R.id.chatPriya).setOnClickListener {
            val i = Intent(this, ChatActivity::class.java)
            i.putExtra("NAME", "Priya")
            startActivity(i)
        }
        findViewById<LinearLayout>(R.id.chatRahul).setOnClickListener {
            val i = Intent(this, ChatActivity::class.java)
            i.putExtra("NAME", "Rahul")
            startActivity(i)
        }
    }
}
