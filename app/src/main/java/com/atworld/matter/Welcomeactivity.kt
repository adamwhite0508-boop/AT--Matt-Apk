package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class WelcomeActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_welcome)

        val etPhone = findViewById<EditText>(R.id.etPhone)
        val btnContinue = findViewById<Button>(R.id.btnContinue)

        btnContinue.setOnClickListener {
            val phone = etPhone.text.toString().trim()
            if (phone.length != 10) {
                Toast.makeText(this, "10 digit ka number daalo", Toast.LENGTH_SHORT).show()
            } else {
                val intent = Intent(this, OtpActivity::class.java)
                intent.putExtra("phone", phone)
                startActivity(intent)
            }
        }
    }
}
