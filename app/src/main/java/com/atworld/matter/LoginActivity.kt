package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class LoginActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_login)

        val prefs = getSharedPreferences("ATWorld", MODE_PRIVATE)
        // Agar pehle se login hai to seedha andar - dobara login nahi mangega
        if (prefs.getString("myNum", null) != null) {
            startActivity(Intent(this, MainActivity::class.java))
            finish()
            return
        }

        val etPhone = findViewById<EditText>(R.id.etPhone)
        val btnNext = findViewById<Button>(R.id.btnNext)

        btnNext.setOnClickListener {
            val phone = etPhone.text.toString()
            if (phone.length == 10) {
                // Bina OTP ke seedha login - 100% Offline Working!
                prefs.edit().putString("myNum", phone).putString("myName", "Me").apply()
                Toast.makeText(this, "Welcome! Login ho gaya!", Toast.LENGTH_SHORT).show()
                val i = Intent(this, MainActivity::class.java)
                i.putExtra("phone", phone)
                startActivity(i)
                finish()
            } else {
                Toast.makeText(this, "10 digit number daalo", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
