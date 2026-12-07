package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.LinearLayout
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        supportActionBar?.hide()
        setContentView(R.layout.activity_main)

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
