package com.atworld.matter

import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class AccountActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_account)

        findViewById<TextView>(R.id.btnBack).setOnClickListener { finish() }

        val etName = findViewById<EditText>(R.id.etName)
        val etAbout = findViewById<EditText>(R.id.etAbout)
        val prefs = getSharedPreferences("atworld", MODE_PRIVATE)
        etName.setText(prefs.getString("name", "AT World User"))
        etAbout.setText(prefs.getString("about", "Hey there! I am using AT World"))

        findViewById<Button>(R.id.btnSave).setOnClickListener {
            prefs.edit()
                .putString("name", etName.text.toString())
                .putString("about", etAbout.text.toString())
                .apply()
            Toast.makeText(this, "Saved ✅", Toast.LENGTH_SHORT).show()
            finish()
        }
    }
}
