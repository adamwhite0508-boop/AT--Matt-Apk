package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class LoginActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_login)

        val email = findViewById<EditText>(R.id.email)
        val password = findViewById<EditText>(R.id.password)
        val btnLogin = findViewById<Button>(R.id.btnLogin)
        val tvSkip = findViewById<TextView>(R.id.tvSkip)
        val tvForgot = findViewById<TextView>(R.id.tvForgot)

        tvSkip.setOnClickListener {
            startActivity(Intent(this, MainActivity::class.java))
            finish()
        }

        tvForgot.setOnClickListener {
            val emailText = email.text.toString().trim()
            if (emailText.isEmpty()) {
                Toast.makeText(this, "Pehle Mobile / Email daalo", Toast.LENGTH_SHORT).show()
            } else {
                Toast.makeText(this, "Password reset link $emailText par bhej diya!", Toast.LENGTH_LONG).show()
            }
        }

        btnLogin.setOnClickListener {
            val emailText = email.text.toString().trim()
            val passText = password.text.toString().trim()
            if (emailText.isEmpty() || passText.isEmpty()) {
                Toast.makeText(this, "Mobile / Email aur Password daalo", Toast.LENGTH_SHORT).show()
            } else {
                startActivity(Intent(this, MainActivity::class.java))
                finish()
            }
        }
    }
}
