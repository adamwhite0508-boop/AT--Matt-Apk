package com.atworld.matter
import android.content.Intent
import android.os.Bundle
import android.provider.MediaStore
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import java.text.SimpleDateFormat
import java.util.*
class ChatActivity : AppCompatActivity() {
    private lateinit var adapter: ChatAdapter
    private val msgs = mutableListOf<ChatMsg>()
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)
        val name = intent.getStringExtra("name") ?: "Priya"
        findViewById<TextView>(R.id.tvName).text = name
        adapter = ChatAdapter(msgs)
        val rv = findViewById<RecyclerView>(R.id.rvMessages)
        rv.layoutManager = LinearLayoutManager(this)
        rv.adapter = adapter
        msgs.add(ChatMsg("Hii $name! Kaise ho?", false, "7:20 PM"))
        adapter.notifyDataSetChanged()
        findViewById<Button>(R.id.btnVoiceCall).setOnClickListener { val i = Intent(this, CallActivity::class.java); i.putExtra("name", name); startActivity(i) }
        findViewById<Button>(R.id.btnVideoCall).setOnClickListener { val i = Intent(this, VideoCallActivity::class.java); i.putExtra("name", name); startActivity(i) }
        findViewById<Button>(R.id.btnCamera).setOnClickListener { startActivity(Intent(MediaStore.ACTION_IMAGE_CAPTURE)) }
        findViewById<Button>(R.id.btnSend).setOnClickListener {
            val et = findViewById<EditText>(R.id.etMessage)
            val msg = et.text.toString().trim()
            if (msg.isNotEmpty()) {
                val time = SimpleDateFormat("h:mm a", Locale.getDefault()).format(Date())
                adapter.add(ChatMsg(msg, true, time)); rv.scrollToPosition(msgs.size - 1); et.setText("")
                rv.postDelayed({ adapter.add(ChatMsg("Haan bhai, mast! Tu bata?", false, time)); rv.scrollToPosition(msgs.size - 1) }, 1000)
            }
        }
    }
}
