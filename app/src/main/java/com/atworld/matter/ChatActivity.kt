package com.atworld.matter
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity
class ChatActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)
        val name = intent.getStringExtra("name") ?: "Chat"
        findViewById<TextView>(R.id.tvName).text = name
        val etMsg = findViewById<EditText>(R.id.etMsg)
        val tvChat = findViewById<TextView>(R.id.tvChat)
        findViewById<Button>(R.id.btnSend).setOnClickListener {
            tvChat.append("\nYou: ${etMsg.text}\n"); etMsg.setText("")
        }
    }
}
