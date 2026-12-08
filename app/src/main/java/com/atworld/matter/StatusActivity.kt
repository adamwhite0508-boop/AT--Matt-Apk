package com.atworld.matter
import android.net.Uri
import android.os.Bundle
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity

class StatusActivity : AppCompatActivity() {
    private val statuses = mutableListOf("Priya: Beach Photo 🏖️ - 2h pehle", "Rahul: Gym Video 💪 - 5h pehle", "Tu: Mera Status - Abhi")
    private lateinit var adapter: ArrayAdapter<String>
    private val pickStatus = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) { statuses.add(0, "Tu: Naya Status 📸 - Abhi"); adapter.notifyDataSetChanged(); Toast.makeText(this, "Status lag gaya! 24h rahega", Toast.LENGTH_SHORT).show() }
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_status)
        val lv = findViewById<ListView>(R.id.lvStatus)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, statuses)
        lv.adapter = adapter
        lv.setOnItemClickListener { _, _, pos, _ -> Toast.makeText(this, "Dekh rahe ho: ${statuses[pos]}", Toast.LENGTH_LONG).show() }
        findViewById<Button>(R.id.btnAddStatus).setOnClickListener { pickStatus.launch("image/*") }
        findViewById<Button>(R.id.btnStatusCall).setOnClickListener { Toast.makeText(this, "📞 Voice Call lag rahi hai... (Demo)", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnStatusVideo).setOnClickListener { Toast.makeText(this, "📹 Video Call lag rahi hai... (Demo)", Toast.LENGTH_SHORT).show() }
    }
}
