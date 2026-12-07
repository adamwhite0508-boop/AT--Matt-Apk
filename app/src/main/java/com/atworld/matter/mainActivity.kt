package com.atworld.matter
import android.content.Intent
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        val names = listOf("Priya", "Adan", "Rahul", "Sneha", "Aman")
        val rv = findViewById<RecyclerView>(R.id.rvChats)
        rv.layoutManager = LinearLayoutManager(this)
        rv.adapter = HomeAdapter(names) { name ->
            val i = Intent(this, ChatActivity::class.java)
            i.putExtra("name", name)
            startActivity(i)
        }
    }
}
