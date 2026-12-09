package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val rv = findViewById<RecyclerView>(R.id.rvChats)
        rv.layoutManager = LinearLayoutManager(this)

        val names = listOf(
            "👤 My Profile",
            "Priya",
            "Adan",
            "Rahul",
            "Sneha",
            "AT AI 🤖",
            "👥 Group Chat",
            "📸 Status + Call"
        )

        rv.adapter = HomeAdapter(names) { name ->
            Toast.makeText(this, "Clicked: $name", Toast.LENGTH_SHORT).show()
            try {
                when {
                    name.contains("My Profile") -> startActivity(Intent(this, ProfileActivity::class.java))
                    name.contains("AT AI") -> startActivity(Intent(this, AichatActivity::class.java))
                    name.contains("Group") -> startActivity(Intent(this, GroupActivity::class.java))
                    name.contains("Status") -> startActivity(Intent(this, StatusActivity::class.java))
                    else -> {
                        val i = Intent(this, ChatActivity::class.java)
                        i.putExtra("name", name)
                        startActivity(i)
                    }
                }
            } catch (e: Exception) {
                Toast.makeText(this, "Error: ${e.message}", Toast.LENGTH_LONG).show()
            }
        }

        findViewById<Button>(R.id.btnGroup)?.setOnClickListener {
            startActivity(Intent(this, GroupActivity::class.java))
        }
        findViewById<Button>(R.id.btnAi)?.setOnClickListener {
            startActivity(Intent(this, AichatActivity::class.java))
        }
        findViewById<Button>(R.id.btnStatusMain)?.setOnClickListener {
            startActivity(Intent(this, StatusActivity::class.java))
        }
    }
}
