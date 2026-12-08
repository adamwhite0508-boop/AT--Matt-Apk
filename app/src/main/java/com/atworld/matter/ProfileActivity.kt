package com.atworld.matter
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate

class ProfileActivity : AppCompatActivity() {
    private val pickDP = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) Toast.makeText(this, "DP lag gayi! 📸", Toast.LENGTH_SHORT).show()
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_profile)
        val etName = findViewById<EditText>(R.id.etName)
        val btnDone = findViewById<Button>(R.id.btnDone)
        btnDone.setOnClickListener {
            val name = etName.text.toString()
            if (name.isNotEmpty()) {
                startActivity(Intent(this, MainActivity::class.java))
                finish()
            } else {
                Toast.makeText(this, "Naam daalo bhai", Toast.LENGTH_SHORT).show()
            }
        }
        // Naya - DP + Dark Mode
        findViewById<Button>(R.id.btnDP)?.setOnClickListener { pickDP.launch("image/*") }
        findViewById<Switch>(R.id.switchDark)?.setOnCheckedChangeListener { _, isOn ->
            if (isOn) AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_YES)
            else AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_NO)
        }
    }
}
