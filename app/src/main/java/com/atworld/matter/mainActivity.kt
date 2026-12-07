package com.atworld.matter
import android.content.Intent
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity
class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        val phone = intent.getStringExtra("phone") ?: ""
        findViewById<TextView>(R.id.tvHello).text = "Hello, $phone"
        val names = listOf("Adan","Priya","Rahul","Sana","Aman")
        val listView = findViewById<ListView>(R.id.listChats)
        listView.adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, names)
        listView.setOnItemClickListener { _,_,pos,_ ->
            val i = Intent(this, ChatActivity::class.java)
            i.putExtra("name", names[pos]); startActivity(i)
        }
        findViewById<Button>(R.id.btnLogout).setOnClickListener {
            startActivity(Intent(this, LoginActivity::class.java)); finish()
        }
    }
}
