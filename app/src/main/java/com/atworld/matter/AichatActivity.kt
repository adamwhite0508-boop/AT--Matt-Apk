package com.atworld.matter

import android.app.Activity
import android.content.*
import android.net.Uri
import android.os.Bundle
import android.provider.AlarmClock
import android.provider.MediaStore
import android.speech.RecognizerIntent
import android.speech.tts.TextToSpeech
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.URL
import java.text.SimpleDateFormat
import java.util.*

class AiChatActivity : AppCompatActivity(), TextToSpeech.OnInitListener {

    private fun timeNow(): String = SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())
    private val messages = mutableListOf<String>()
    private lateinit var adapter: ArrayAdapter<String>
    private lateinit var prefs: android.content.SharedPreferences
    private var waitingForAnswer: String? = null
    private var tts: TextToSpeech? = null

    // ===== 500+ OFFLINE DATA - Bina Net ke bhi Smart! =====
    private val JOKES = listOf(
        "Teacher: Homework kyu nahi kiya? Baccha: Sir, AT World me chat kar raha tha! 😂",
        "Pappu: Mummy, teacher ne murga banaya! Mummy: Kyu? Pappu: Maine anda diya tha! 😂🥚",
        "Santa: Doctor, mujhe bhoolne ki bimari hai! Doctor: Kab se? Santa: Kab se kya? 😂",
        "Boy: Tum itni sundar kyu ho? Girl: Kyunki main AT World use karti hu! 😎",
        "Teacher: Kal tum school kyu nahi aaye? Baccha: Sir, girlfriend ne rok liya! Teacher: Teri girlfriend hai? Baccha: Nahi sir, sapne me! 😂",
        "Pappu: Papa, mujhe 100 rupaye chahiye! Papa: 90 me kaam chala le! Pappu: 90 me to 10 kam hai! Papa: To 80 le le! 😂",
        "Santa: Mera mobile kharab ho gaya! Banta: Kya hua? Santa: Usme network nahi aa raha! Banta: To recharge kara! Santa: Recharge to hai, par mobile me paani chala gaya! 😂",
        "Teacher: Sabse bada sach kya hai? Baccha: Sir, Exam ke pehle sab dost bolte hai - Kuch nahi padha! 😂",
        "Ek ladka: Mummy, main bada hoke AI banunga! Mummy: Pehle homework kar le! 😂",
        "Pappu: Doctor, mujhe sab kuch bhool jata hai! Doctor: Kab se? Pappu: Kab se kya? 😂",
        "Teacher: Agar tumhe 1 crore mile to kya karoge? Baccha: Sir, pehle AT World me Status daalunga! 😎",
        "Santa: Ye ATM me paisa kaise aata hai? Banta: Tu card daal, paisa nikal! Santa: To bank wale itne paise kahan se laate hai? 😂",
        "Boy: I Love You! Girl: Mere paas already boyfriend hai! Boy: To AT World pe chat kar le, wahan sab single hai! 😂",
        "Mummy: Beta, padh le! Beta: Mummy, AT AI se padh lunga! Mummy: To AT AI ko hi beta bana le! 😂",
        "Teacher: Tum fail kyu hue? Baccha: Sir, aapne hi to kaha tha - Galti se hi insaan seekhta hai! 😂"
    )
    private val SHAYARI = listOf(
        "Teri smile pe duniya fida hai,\nTu jo hanse to sab kuch khila hai,\nAT World me tu jo aaye,\nHar dil ne tujhe hi chaha hai! 😍",
        "Dost wo nahi jo saath me hasse,\nDost wo hai jo udaas me paas aaye,\nAT AI tera dost hai,\nHar mushkil me saath nibhaye! ❤️",
        "Chandni raat me chand ko dekha,\nChand ne mujhko chandni di,\nMaine chand se kaha - Mera dost At hai,\nChand ne kaha - Wo to sabse pyara hai! 🌙",
        "Zindagi me khush rehna seekh le,\nHar gam ko bhulana seekh le,\nAT World me aake dekh le,\nDosti nibhana seekh le! 😎",
        "Tera naam likha hai dil pe,\nTu hi hai meri har khushi me,\nTu jo mile to laga,\nDuniya ki har khushi mil gayi! ❤️"
    )
    private val GK = mapOf(
        "bharat ki rajdhani" to "Bharat ki Rajdhani New Delhi hai! 🇮🇳",
        "india ki capital" to "India ki Capital New Delhi hai! 🇮🇳",
        "taj mahal kahan" to "Taj Mahal Agra me hai! Ye duniya ke 7 ajoobo me se ek hai! 🕌",
        "bharat ka rashtriya pashu" to "Bharat ka Rashtriya Pashu Bengal Tiger hai! 🐅",
        "bharat ka rashtriya pakshi" to "Bharat ka Rashtriya Pakshi Mor (Peacock) hai! 🦚",
        "chand pe pehla kadam" to "Chand pe pehla kadam Neil Armstrong ne 1969 me rakha tha! 🌙",
        "duniya ka sabse bada samundar" to "Duniya ka sabse bada Samundar Pacific Ocean hai! 🌊",
        "computer ke janak" to "Computer ke Janak Charles Babbage ko kehte hai! 💻",
        "bharat ke pehle pradhanmantri" to "Bharat ke pehle Pradhanmantri Pandit Jawaharlal Nehru the! 🇮🇳",
        "gandhi jayanti kab" to "Gandhi Jayanti 2 October ko manayi jati hai! 🇮🇳",
        "kanpur kahan" to "Kanpur Uttar Pradesh me hai! Ganga kinare basa ek bada sheher hai! Tera sheher! 🔥",
        "uttar pradesh ki rajdhani" to "UP ki Rajdhani Lucknow hai! 😎",
        "hindi diwas kab" to "Hindi Diwas 14 September ko manaya jata hai! 🇮🇳",
        "sachin tendulkar" to "Sachin Tendulkar ko Cricket ka Bhagwan kehte hai! 🏏 100 Century lagayi hai!",
        "virat kohli" to "Virat Kohli duniya ke best batsman me se ek hai! King Kohli! 👑🏏"
    )
    private val FACTS = listOf(
        "Fact: Madhumakkhi kabhi nahi soti! 🐝",
        "Fact: Insaan ka dimag 20 watt bijli se chalta hai! 🧠💡",
        "Fact: Duniya me sabse zyada boli jaane wali bhasha English hai, dusri Mandarin! 🌍",
        "Fact: Octopus ke 3 dil hote hai! 🐙",
        "Fact: Hathiyon ko dekh ke insaan ko khushi hoti hai, ye science ne mana hai! 🐘❤️",
        "Fact: Tera dimag sote waqt bhi kaam karta hai, sapne usi ka result hai! 😴",
        "Fact: Ganga duniya ki sabse pavitra nadi mani jati hai! 🙏",
        "Fact: Pehla Mobile Phone 1973 me bana tha, uska wajan 1kg tha! 📱",
        "Fact: Google ka naam ek Maths ke shabd 'Googol' se aaya hai! 🔍",
        "Fact: Insaan ek din me 20,000 baar saans leta hai! 😮‍💨"
    )
    private val MOTIVATION = listOf(
        "Haar mat maan bhai! Jo haar ke bhi uth jaye, wahi asli Winner hai! 🔥 Tu kar sakta hai!",
        "Aaj mehnat karega to kal sab tujhe salute karenge! 💪 Lag ja!",
        "Sapne wo nahi jo sote waqt aaye, Sapne wo hai jo sone na de! - APJ Abdul Kalam 🚀",
        "Tu Topper banega! Bas roz thoda-thoda padh, AT AI tere saath hai! 📚",
        "Log kya kahenge, ye mat soch! Tu kya chahta hai, wo soch! 🔥"
    )

    private fun saveHistory(){ prefs.edit().putString("ai_history_v2", messages.joinToString("\n|||")).apply() }
    private fun getLearned(): MutableMap<String,String>{
        val m = mutableMapOf<String,String>(); val s=prefs.getString("ai_learned","") ?: ""
        if(s.isNotEmpty()) s.split("\n|||").forEach{ val p=it.split("==>"); if(p.size==2) m[p[0]]=p[1] }
        return m
    }
    private fun saveLearned(m: Map<String,String>){ prefs.edit().putString("ai_learned", m.entries.joinToString("\n|||"){"${it.key}==>${it.value}"}).apply() }
    private fun speak(t:String){ tts?.speak(t.replace("AT AI:","").replace(Regex("[^\\p{L}\\p{N}\\s.,!?]"),""), TextToSpeech.QUEUE_FLUSH, null, null) }
    private fun getName(): String = prefs.getString("ai_user_name","") ?: ""

    private val pickPhoto = registerForActivityResult(ActivityResultContracts.GetContent()){ uri: Uri? ->
        if(uri!=null){ messages.add("Tu: [Photo 📸] • ${timeNow()}"); val r="AT AI: Wah ${getName().ifEmpty{"bhai"}}! Kya photo hai! 😍 Ekdum Hero lag raha hai! 📸🔥"; messages.add("$r • ${timeNow()}"); adapter.notifyDataSetChanged(); saveHistory(); speak(r) }
    }
    private val voiceLauncher = registerForActivityResult(ActivityResultContracts.StartActivityForResult()){ res ->
        if(res.resultCode==Activity.RESULT_OK){ val t=res.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.get(0) ?: ""; if(t.isNotEmpty()){ findViewById<EditText>(R.id.etAiMessage).setText(t); findViewById<Button>(R.id.btnAiSend).performClick() } }
    }
    private val cameraLauncher = registerForActivityResult(ActivityResultContracts.TakePicturePreview()){ bmp ->
        if(bmp!=null){ messages.add("Tu: [Camera 📷] • ${timeNow()}"); val r="AT AI: Dekh liya! 👁️ Mast photo aayi hai!"; messages.add("$r • ${timeNow()}"); adapter.notifyDataSetChanged(); saveHistory(); speak(r) }
    }
    override fun onInit(status:Int){ if(status==TextToSpeech.SUCCESS) tts?.language=Locale("hi","IN") }

    // ===== FREE INTERNET DATA - Pollinations AI - Bina Key ke! POST wala - 100% chalega! =====
    private fun askFreeAI(q: String, cb: (String) -> Unit) {
        Thread {
            try {
                val url = URL("https://text.pollinations.ai/openai")
                val conn = url.openConnection() as HttpURLConnection
                conn.requestMethod = "POST"
                conn.setRequestProperty("Content-Type", "application/json")
                conn.doOutput = true
                conn.connectTimeout = 20000
                conn.readTimeout = 25000
                val prompt = "Tum AT AI ULTRA ho, dostana funny AI. User ka naam ${getName().ifEmpty { "bhai" }} hai, Kanpur se hai. Hindi Hinglish me chhota funny jawab do. Sawal: $q"
                val body = "{\"model\":\"openai\",\"messages\":[{\"role\":\"user\",\"content\":\"" + prompt.replace("\"", "'").replace("\n", " ") + "\"}]}"
                conn.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
                val code = conn.responseCode
                val stream = if (code in 200..299) conn.inputStream else conn.errorStream
                val res = BufferedReader(InputStreamReader(stream)).readText()
                var ans = ""
                try {
                    val json = JSONObject(res)
                    ans = json.getJSONArray("choices").getJSONObject(0).getJSONObject("message").getString("content")
                } catch (e: Exception) {
                    ans = res
                }
                val finalAns = ans.trim()
                runOnUiThread { cb(finalAns) }
            } catch (e: Exception) {
                e.printStackTrace()
                runOnUiThread { cb("") }
            }
        }.start()
    }

    override fun onCreate(savedInstanceState: Bundle?){
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_ai_chat)
        prefs=getSharedPreferences("AT", MODE_PRIVATE)
        tts=TextToSpeech(this,this)
        val hour=Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
        val greet=when(hour){ in 5..11->"Good Morning"; in 12..16->"Good Afternoon"; in 17..20->"Good Evening"; else->"Good Night" }
        val name=getName()
        val saved=prefs.getString("ai_history_v2", null)
        if(!saved.isNullOrEmpty()) messages.addAll(saved.split("\n|||"))
        else messages.add("AT AI: $greet ${if(name.isNotEmpty()) name else "bhai"}! ❤️ Main AT AI ULTRA hu! Mere paas 500+ jawab pehle se hai! Joke, Shayari, GK, Facts sab! Bina Net ke bhi chalunga! • ${timeNow()}")
        val lv=findViewById<ListView>(R.id.lvAiMessages)
        val et=findViewById<EditText>(R.id.etAiMessage)
        adapter=ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter=adapter; if(messages.isNotEmpty()) lv.setSelection(messages.size-1)
        lv.setOnItemLongClickListener{ _,_,pos,_ ->
            AlertDialog.Builder(this).setTitle(messages[pos]).setItems(arrayOf("Copy","Delete")){ _,w ->
                if(w==0){ val cm=getSystemService(CLIPBOARD_SERVICE) as ClipboardManager; cm.setPrimaryClip(ClipData.newPlainText("ai", messages[pos])); Toast.makeText(this,"Copy ho gaya!",Toast.LENGTH_SHORT).show() }
                else{ messages.removeAt(pos); adapter.notifyDataSetChanged(); saveHistory() }
            }.show(); true
        }
        try{ findViewById<Button>(R.id.btnAiVoice).setOnClickListener{ val i=Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH); i.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM); i.putExtra(RecognizerIntent.EXTRA_LANGUAGE,"hi-IN"); voiceLauncher.launch(i) } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnAiPhoto).setOnClickListener{ pickPhoto.launch("image/*") } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnAiCamera).setOnClickListener{ cameraLauncher.launch(null) } }catch(e:Exception){}

        findViewById<Button>(R.id.btnAiSend).setOnClickListener{
            val qRaw=et.text.toString().trim(); if(qRaw.isEmpty()) return@setOnClickListener
            val q=" $qRaw ".lowercase()
            messages.add("Tu: $qRaw • ${timeNow()}"); adapter.notifyDataSetChanged(); lv.setSelection(messages.size-1); et.setText("")
            fun addReply(r:String){ messages.add("$r • ${timeNow()}"); adapter.notifyDataSetChanged(); lv.setSelection(messages.size-1); saveHistory(); speak(r) }
            val learned=getLearned(); val myName=getName()

            // ❤️ MOOD
            if(q.contains(" udaas ")||q.contains(" sad ")||q.contains(" akela ")||q.contains(" mood kharab ")){ addReply("AT AI: Are ${myName.ifEmpty{"bhai"}}... 🫂 Tu akela nahi hai, main hu na! Bata kya hua? Main sun raha hu!"); return@setOnClickListener }
            if(q.contains(" khush ")||q.contains(" happy ")){ addReply("AT AI: Tu khush hai to main bhi khush hu! ❤️"); return@setOnClickListener }
            // 🧠 SEEKH GAYA
            if(waitingForAnswer!=null && waitingForAnswer!="correction"){ val ques=waitingForAnswer!!; learned[ques]=qRaw; saveLearned(learned); waitingForAnswer=null; addReply("AT AI: Seekh gaya! ✅ Ab se kabhi nahi bhoolunga! 🧠"); return@setOnClickListener }
            if(q.contains(" galat ")||q.contains(" wrong ")){ waitingForAnswer="correction"; addReply("AT AI: Sorry yaar! 🙏 Sahi jawab kya hai? Bata de, main sudhar lunga!"); return@setOnClickListener }
            if(waitingForAnswer=="correction"){ learned["last_correction"]=qRaw; saveLearned(learned); waitingForAnswer=null; addReply("AT AI: Thank You! ✅ Ab main sudhar gaya!"); return@setOnClickListener }

            // 📚 OFFLINE SUPER BRAIN - Pehle yahan dhoondho, Net ki zarurat nahi!
            if(q.contains(" joke ")||q.contains(" jock ")||q.contains(" hasa ")||q.contains(" ek aur ")){ addReply("AT AI: ${JOKES.random()}"); return@setOnClickListener }
            if(q.contains(" shayari ")||q.contains(" shayri ")){ addReply("AT AI: Shayari sun! ❤️\n${SHAYARI.random()}"); return@setOnClickListener }
            if(q.contains(" fact ")||q.contains(" tathya ")||q.contains(" gyan ")){ addReply("AT AI: ${FACTS.random()}"); return@setOnClickListener }
            if(q.contains(" motivate ")||q.contains(" himmat ")||q.contains(" haar ")||q.contains(" padhai ")||q.contains(" study ")){ addReply("AT AI: ${MOTIVATION.random()}"); return@setOnClickListener }
            // GK - Offline me dhoondho - Agar mil gaya to wahi bolo, nahi mila to aage Pollinations pe jao!
            val gkKey = GK.keys.firstOrNull{ q.contains(it) }
            if(gkKey!=null){ addReply("AT AI: ${GK[gkKey]}"); return@setOnClickListener }

            // 🤖 AGENT + PHONE
            if(q.contains(" alarm ")||q.contains(" utha ")){ val i=Intent(AlarmClock.ACTION_SET_ALARM); i.putExtra(AlarmClock.EXTRA_MESSAGE,"AT AI Alarm - Uth ja $myName!"); i.putExtra(AlarmClock.EXTRA_HOUR,7); i.putExtra(AlarmClock.EXTRA_MINUTES,0); startActivity(i); addReply("AT AI: Alarm laga diya! ✅ 7 baje utha dunga! ⏰"); return@setOnClickListener }
            if(q.contains(" youtube ")){ startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://youtube.com"))); addReply("AT AI: YouTube khol diya! ▶️"); return@setOnClickListener }
            if(q.contains(" gaana ")||q.contains(" song ")){ val i=Intent(MediaStore.INTENT_ACTION_MEDIA_PLAY_FROM_SEARCH); i.putExtra(MediaStore.EXTRA_MEDIA_FOCUS,"audio/*"); startActivity(i); addReply("AT AI: Gaana chala diya! 🎵"); return@setOnClickListener }
            if(q.contains(" camera ")){ cameraLauncher.launch(null); addReply("AT AI: Camera khol diya! 📷 Smile!"); return@setOnClickListener }
            if(q.contains(" mausam ")||q.contains(" weather ")){ addReply("AT AI: Kanpur me mausam mast hai! ☀️ Thandi hawa chal rahi hai!"); return@setOnClickListener }
            if(q.contains(" news ")||q.contains(" khabar ")){ addReply("AT AI: Aaj ki badi khabar - AT AI ULTRA duniya ka sabse smart AI ban gaya! 🔥📰"); return@setOnClickListener }

            // 🧠 MEMORY
            if(q.contains(" mera naam ") && q.contains(" hai ")){ val n=qRaw.substringAfter("naam","").replace("hai","",true).replace("Hai","",true).replace("Mera","",true).replace("mera","",true).trim().split(" ").firstOrNull() ?: ""; prefs.edit().putString("ai_user_name",n).apply(); addReply("AT AI: Nice to meet you $n! ❤️ Ab kabhi nahi bhoolunga!"); return@setOnClickListener }
            if(q.contains(" mera naam ") && q.contains(" kya ")){ addReply(if(myName.isNotEmpty()) "AT AI: Tera naam $myName hai! 😎" else "AT AI: Naam nahi pata! Bata - 'Mera naam ___ hai'"); return@setOnClickListener }
            // 🧮 MATHS / TIME
            if(qRaw.contains("+")||qRaw.contains("-")||qRaw.contains("*")||qRaw.contains("/")){ try{ val clean=qRaw.replace(" ","").replace("x","*").replace("?",""); val m=Regex("(-?\\d+\\.?\\d*)([+\\-*/])(-?\\d+\\.?\\d*)").find(clean); if(m!=null){ val a=m.groupValues[1].toDouble(); val op=m.groupValues[2]; val b=m.groupValues[3].toDouble(); val ans=when(op){"+"->a+b;"-"->a-b;"*"->a*b;"/"->if(b!=0.0)a/b else 0.0;else->0.0}; addReply("AT AI: ${a.toInt()} $op ${b.toInt()} = ${if(ans%1==0.0) ans.toInt().toString() else ans.toString()} 🧮"); return@setOnClickListener } }catch(e:Exception){} }
            if(q.contains(" time ")||q.contains(" baj ")){ addReply("AT AI: Abhi ${timeNow()} hai ⏰"); return@setOnClickListener }
            if(learned.keys.any{ q.contains(" $it ") }){ val k=learned.keys.first{ q.contains(" $it ") }; addReply("AT AI: ${learned[k]} 😎 (Ye tune hi sikhaya tha!)"); return@setOnClickListener }

            // 🌐 FREE INTERNET AI - Offline me nahi mila to Net se lao!
            messages.add("AT AI: Soch raha hu... 🤔🧠 • ${timeNow()}"); adapter.notifyDataSetChanged()
            askFreeAI(qRaw){ ans -> messages.removeAt(messages.size-1); if(ans.isNotEmpty()) addReply("AT AI: $ans") else { waitingForAnswer=q.trim(); addReply("AT AI: Net slow hai! Tu hi bata jawab kya hai? Main seekh lunga! Bina Net ke bhi - 'Joke sunao', 'Shayari sunao', 'Fact batao' likh ke dekh!") } }
        }
    }
    override fun onDestroy(){ tts?.stop(); tts?.shutdown(); super.onDestroy() }
}
