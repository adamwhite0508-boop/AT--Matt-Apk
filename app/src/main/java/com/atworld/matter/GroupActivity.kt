package com.atworld.matter
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity

class GroupActivity : AppCompatActivity() {
    private val messages = mutableListOf("Rahul: Hi sab! 👋", "Priya: Hello Group! ❤️")
    private lateinit var adapter: ArrayAdapter<String>
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_group)
        val groupName = intent.getStringExtra("groupName") ?: "Mera Group"
        findViewById<TextView>(R.id.tvGroupName).text = groupName + " (3 members)"
        val lv = findViewById<ListView>(R.id.lvGroupMessages)
        val et = findViewById<EditText>(R.id.etGroupMessage)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter = adapter
        findViewById<Button>(R.id.btnGroupSend).setOnClickListener {
            val m = et.text.toString()
            if (m.isNotEmpty()) { messages.add("Tu: $m ✓✓"); adapter.notifyDataSetChanged(); et.setText("") }
        }
        findViewById<Button>(R.id.btnGroupCall).setOnClickListener {
            Toast.makeText(this, "Group Voice Call shuru... (Demo)", Toast.LENGTH_SHORT).show()
        }
        findViewById<Button>(R.id.btnGroupVideo).setOnClickListener {
            Toast.makeText(this, "Group Video Call shuru... (Demo)", Toast.LENGTH_SHORT).show()
        }
    }
}
