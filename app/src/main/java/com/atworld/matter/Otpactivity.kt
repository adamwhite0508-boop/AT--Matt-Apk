package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class OtpActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_otp)

        val etOtp = findViewById<EditText>(R.id.etOtp)
        val btnVerify = findViewById<Button>(R.id.btnVerify)

        btnVerify.setOnClickListener {
            val otp = etOtp.text.toString()
            if (otp == "123456") {
                startActivity(Intent(this, ProfileActivity::class.java))
            } else {
                Toast.makeText(this, "Galat OTP! 123456 daalo", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
