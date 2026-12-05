package com.atworld.matters

import android.content.Intent
import android.os.Bundle
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import com.google.android.material.floatingactionbutton.FloatingActionButton

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val chatAdam = findViewById<TextView>(R.id.chatAdam)
        chatAdam.setOnClickListener {
            startActivity(Intent(this, ChatActivity::class.java))
        }

        val fab = findViewById<FloatingActionButton>(R.id.fabNewChat)
        fab.setOnClickListener {
            Toast.makeText(this, "New Chat", Toast.LENGTH_SHORT).show()
        }
    }
}
