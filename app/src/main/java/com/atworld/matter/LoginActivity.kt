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

        val etPhone = findViewById<EditText>(R.id.etPhone)
        val etOtp = findViewById<EditText>(R.id.etOtp)
        val btnLogin = findViewById<Button>(R.id.btnLogin)

        btnLogin.setOnClickListener {
            val phone = etPhone.text.toString().trim()
            val otp = etOtp.text.toString().trim()

            if (phone.isEmpty() || otp.isEmpty()) {
                Toast.makeText(this, "Phone aur OTP daalo", Toast.LENGTH_SHORT).show()
                return@setOnClickListener
            }

            if (otp == "1234") {
                val prefs = getSharedPreferences("MattPrefs", MODE_PRIVATE)
                prefs.edit().putString("userName", phone).apply()
                startActivity(Intent(this, MainActivity::class.java))
                finish()
            } else {
                Toast.makeText(this, "Galat OTP", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
