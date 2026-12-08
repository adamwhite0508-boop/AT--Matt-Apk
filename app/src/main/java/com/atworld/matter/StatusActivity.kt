package com.atworld.matter
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

class StatusActivity : AppCompatActivity() {
    private val statuses = mutableListOf("Priya: Beach Photo 🏖️ - 2h pehle", "Rahul: Gym Video 💪 - 5h pehle")
    private lateinit var adapter: ArrayAdapter<String>
    private lateinit var prefs: android.content.SharedPreferences

    private val pickStatus = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) {
            // FIX: Status ab save hoga - Band karke kholo to bhi rahega
            prefs.edit().putString("myStatus", uri.toString()).apply()
            statuses.add(0, "Tu: Naya Status 📸 - Abhi")
            adapter.notifyDataSetChanged()
            Toast.makeText(this, "Status lag gaya! 24h rahega", Toast.LENGTH_SHORT).show()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_status)
        prefs = getSharedPreferences("AT", MODE_PRIVATE)

        // FIX: Purana Status wapas lao
        if (prefs.getString("myStatus", null) != null) {
            statuses.add(0, "Tu: Mera Status 📸 - Abhi")
        }

        val lv = findViewById<ListView>(R.id.lvStatus)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, statuses)
        lv.adapter = adapter

        lv.setOnItemClickListener { _, _, pos, _ ->
            val s = statuses[pos]
            if (s.startsWith("Tu:") && prefs.getString("myStatus", null) != null) {
                // Apna Status - Photo kholo
                val i = Intent(Intent.ACTION_VIEW)
                i.setDataAndType(Uri.parse(prefs.getString("myStatus", "")), "image/*")
                try { startActivity(i) } catch (e: Exception) { Toast.makeText(this, "Status: $s", Toast.LENGTH_LONG).show() }
            } else {
                Toast.makeText(this, "Dekh rahe ho: $s", Toast.LENGTH_LONG).show()
            }
        }

        lv.setOnItemLongClickListener { _, _, pos, _ ->
            if (statuses[pos].startsWith("Tu:")) {
                AlertDialog.Builder(this).setTitle("Status Delete karein?")
                    .setPositiveButton("Delete") { _, _ ->
                        prefs.edit().remove("myStatus").apply()
                        statuses.removeAt(pos); adapter.notifyDataSetChanged()
                        Toast.makeText(this, "Status delete ho gaya!", Toast.LENGTH_SHORT).show()
                    }.setNegativeButton("Cancel", null).show()
            }
            true
        }

        findViewById<Button>(R.id.btnAddStatus).setOnClickListener { pickStatus.launch("image/*") }

        // FIX: Ab Demo nahi - Real Dialer khulega
        findViewById<Button>(R.id.btnStatusCall).setOnClickListener {
            val i = Intent(Intent.ACTION_DIAL)
            i.data = Uri.parse("tel:+91")
            startActivity(i)
        }
        findViewById<Button>(R.id.btnStatusVideo).setOnClickListener {
            Toast.makeText(this, "📹 Video Call ke liye number chahiye - Pehle Voice Call try karo!", Toast.LENGTH_LONG).show()
        }
    }
}
