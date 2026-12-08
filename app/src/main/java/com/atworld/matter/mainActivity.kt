package com.atworld.matter
import android.content.Intent
import android.os.Bundle
import android.widget.Button
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val dark = getSharedPreferences("AT", MODE_PRIVATE).getBoolean("dark", false)
        AppCompatDelegate.setDefaultNightMode(if (dark) AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        val names = listOf("👤 My Profile", "Priya", "Adan", "Rahul", "Sneha", "AT AI 🤖", "👥 Group Chat", "📸 Status + Call")
        val rv = findViewById<RecyclerView>(R.id.rvChats)
        rv.layoutManager = LinearLayoutManager(this)
        rv.adapter = HomeAdapter(names) { name ->
            when (name) {
                "👤 My Profile" -> startActivity(Intent(this, ProfileActivity::class.java))
                "AT AI 🤖" -> startActivity(Intent(this, AiChatActivity::class.java))
                "👥 Group Chat" -> startActivity(Intent(this, GroupActivity::class.java))
                "📸 Status + Call" -> startActivity(Intent(this, StatusActivity::class.java))
                else -> { val i = Intent(this, ChatActivity::class.java); i.putExtra("name", name); startActivity(i) }
            }
        }
        findViewById<Button>(R.id.btnGroup)?.setOnClickListener { startActivity(Intent(this, GroupActivity::class.java)) }
        findViewById<Button>(R.id.btnAi)?.setOnClickListener { startActivity(Intent(this, AiChatActivity::class.java)) }
        findViewById<Button>(R.id.btnStatusMain)?.setOnClickListener { startActivity(Intent(this, StatusActivity::class.java)) }
    }
}
