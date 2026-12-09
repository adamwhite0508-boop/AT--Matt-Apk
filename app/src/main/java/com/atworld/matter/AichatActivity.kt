package com.atworld.matter

import android.app.Activity
import android.content.*
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.AlarmClock
import android.provider.MediaStore
import android.speech.RecognizerIntent
import android.speech.tts.TextToSpeech
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.*

class AiChatActivity : AppCompatActivity(), TextToSpeech.OnInitListener {

    private fun timeNow(): String = SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())
    private val messages = mutableListOf<String>() // Format: "ME::text" ya "AI::text"
    private lateinit var adapter: ChatAdapter
    private lateinit var prefs: android.content.SharedPreferences
    private var waitingForAnswer: String? = null
    private var tts: TextToSpeech? = null
    private val handler = Handler(Looper.getMainLooper())

    // ===== PREMIUM CHAT ADAPTER - Bubble Design! =====
    inner class ChatAdapter : BaseAdapter() {
        override fun getCount(): Int = messages.size
        override fun getItem(p: Int): Any = messages[p]
        override fun getItemId(p: Int): Long = p.toLong()
        override fun getView(pos: Int, cv: View?, parent: ViewGroup): View {
            val raw = messages[pos]
            val isMe = raw.startsWith("ME::")
            val text = raw.removePrefix("ME::").removePrefix("AI::")
            val layout = LinearLayout(this@AiChatActivity)
            layout.orientation = LinearLayout.VERTICAL
            layout.setPadding(8, 4, 8, 4)
            layout.gravity = if (isMe) Gravity.END else Gravity.START
            val tv = TextView(this@AiChatActivity)
            tv.text = text
            tv.textSize = 15f
            tv.setPadding(28, 20, 28, 20)
            tv.setTextColor(if (isMe) Color.WHITE else Color.BLACK)
            // Bubble background - Code se hi banaya, koi drawable nahi chahiye!
            val bg = android.graphics.drawable.GradientDrawable()
            bg.cornerRadius = 32f
            bg.setColor(if (isMe) Color.parseColor("#008069") else Color.WHITE)
            tv.background = bg
            // Shadow jaisa feel
            tv.elevation = 4f
            layout.addView(tv)
            val timeTv = TextView(this@AiChatActivity)
            timeTv.text = timeNow()
            timeTv.textSize = 10f
            timeTv.setTextColor(Color.GRAY)
            timeTv.gravity = if (isMe) Gravity.END else Gravity.START
            layout.addView(timeTv)
            return layout
        }
    }

    private val JOKES = listOf(
        "Haha! Suno to sahi 😂\n\nTeacher: Kal homework kyu nahi kiya?\nBaccha: Sir, AT World me chat kar raha tha!\nTeacher: To AT World hi tera homework kar dega?\nBaccha: Haan Sir, AT AI hai na! 😎\n\nKaisa laga? Ek aur chahiye to 'Ek aur joke' likh!",
        "Ek aur mast wala! 😂\n\nPappu: Mummy, teacher ne murga banaya!\nMummy: Kyu?\nPappu: Maine anda diya tha! 🥚\nMummy: To anda kyu diya?\nPappu: Teacher ne hi to bola tha - Anda mat laana, to maine de diya! 😂",
        "Santa wala suno! 😂\n\nSanta: Doctor, mujhe bhoolne ki bimari hai!\nDoctor: Kab se?\nSanta: Kab se kya?\nDoctor: Are bimari kab se hai?\nSanta: Kaun si bimari? 😂😂"
    )
    private val SHAYARI = listOf(
        "Shayari suno! ❤️\n\nTeri smile pe duniya fida hai,\nTu jo hanse to sab kuch khila hai,\nAT World me tu jo aaye,\nHar dil ne tujhe hi chaha hai! 😍\n\nKaisi lagi? Ek aur chahiye to 'Ek aur shayari' likh!",
        "Dost wali Shayari! ❤️\n\nDost wo nahi jo saath me hasse,\nDost wo hai jo udaas me paas aaye,\nAT AI tera dost hai,\nHar mushkil me saath nibhaye!"
    )
    private val GK = mapOf(
        "bharat ki rajdhani" to "Bharat ki Rajdhani New Delhi hai! 🇮🇳\n\nNew Delhi me hi Parliament hai, Rashtrapati Bhavan hai, India Gate hai! Kabhi gaye ho Delhi?",
        "taj mahal kahan" to "Taj Mahal Agra, Uttar Pradesh me hai! 🕌\n\nIse Shahjahan ne apni Biwi Mumtaz ke liye banwaya tha! Ye duniya ke 7 Ajoobo me se ek hai! Kabhi dekhne jaoge?",
        "kanpur kahan" to "Kanpur Uttar Pradesh me hai! 🔥\n\nGanga kinare basa ek bada sheher! Yahan ka Leather, Yahan ka Samosa, Yahan ke log - Sab Famous hai! Tera sheher sabse mast hai!"
    )
    private val FACTS = listOf(
        "Interesting Fact! 🧠\n\nMadhumakkhi kabhi nahi soti! 🐝\nWo poori zindagi kaam karti rehti hai! Isliye kehte hai - Mehnat karne wale ko kabhi haar nahi milti!",
        "Fact suno! 🧠\n\nInsaan ka dimag sirf 20 watt bijli se chalta hai! 💡\nMatlab ek bulb jitni bijli se! Phir bhi duniya ka sabse smart computer hai ye!"
    )
    private val MOTIVATION = listOf(
        "Sun bhai! 🔥\n\nHaar mat maan! Jo haar ke bhi uth jaye, wahi asli Winner hai!\n\nTujhme wo power hai jo kisi me nahi hai! Tu AT World ka King hai! Aaj se thaan le - Main Topper banunga! Main kar sakta hu! 💪\n\nChal, aaj ka ek kaam kar - 1 ghanta padh, fir mujhe bata kaisa laga!",
        "Motivation sun! 🚀\n\nSapne wo nahi jo sote waqt aaye,\nSapne wo hai jo sone na de! - APJ Abdul Kalam\n\nTera sapna kya hai? Mujhe bata, main usko poora karne me help karunga!"
    )

    private fun saveHistory(){ prefs.edit().putString("ai_history_v3", messages.joinToString("\n|||")).apply() }
    private fun getLearned(): MutableMap<String,String>{
        val m = mutableMapOf<String,String>(); val s=prefs.getString("ai_learned","") ?: ""
        if(s.isNotEmpty()) s.split("\n|||").forEach{ val p=it.split("==>"); if(p.size==2) m[p[0]]=p[1] }
        return m
    }
    private fun saveLearned(m: Map<String,String>){ prefs.edit().putString("ai_learned", m.entries.joinToString("\n|||"){"${it.key}==>${it.value}"}).apply() }
    private fun speak(t:String){ tts?.speak(t.replace("AT AI:","").replace(Regex("[^\\p{L}\\p{N}\\s.,!?]"),""), TextToSpeech.QUEUE_FLUSH, null, null) }
    private fun getName(): String = prefs.getString("ai_user_name","") ?: ""

    private val pickPhoto = registerForActivityResult(ActivityResultContracts.GetContent()){ uri: Uri? ->
        if(uri!=null){ addMsg("ME", "[Photo bheji 📸]"); showTypingThen("Wah ${getName().ifEmpty{"bhai"}}! Kya photo hai! 😍\n\nEkdum Hero lag raha hai! Light ekdum perfect hai, Smile ekdum mast hai! Ye wali photo to DP me laga le, sab puchenge - Kahan se khichi? 📸🔥") }
    }
    private val voiceLauncher = registerForActivityResult(ActivityResultContracts.StartActivityForResult()){ res ->
        if(res.resultCode==Activity.RESULT_OK){ val t=res.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.get(0) ?: ""; if(t.isNotEmpty()){ findViewById<EditText>(R.id.etAiMessage).setText(t); findViewById<Button>(R.id.btnAiSend).performClick() } }
    }
    private val cameraLauncher = registerForActivityResult(ActivityResultContracts.TakePicturePreview()){ bmp ->
        if(bmp!=null){ addMsg("ME", "[Camera se photo li 📷]"); showTypingThen("Dekh liya! 👁️\n\nMast photo aayi hai! Background bhi accha hai! Ek aur lo, is baar thoda smile ke saath! 😊") }
    }
    override fun onInit(status:Int){ if(status==TextToSpeech.SUCCESS) tts?.language=Locale("hi","IN") }

    private fun addMsg(who: String, text: String){
        messages.add("$who::$text")
        adapter.notifyDataSetChanged()
        val lv = findViewById<ListView>(R.id.lvAiMessages)
        lv.setSelection(messages.size - 1)
        saveHistory()
    }
    // Typing wala feel - Pehle "likh raha hai..." dikhao, fir jawab!
    private fun showTypingThen(reply: String){
        messages.add("AI::AT AI likh raha hai... ✍️")
        adapter.notifyDataSetChanged()
        val lv = findViewById<ListView>(R.id.lvAiMessages)
        lv.setSelection(messages.size - 1)
        handler.postDelayed({
            messages.removeAt(messages.size - 1)
            addMsg("AI", reply)
            speak(reply)
        }, 900)
    }
    private fun makeStory(name: String, type: String): String {
        return when (type) {
            "horror" -> "Horror Story! 👻\n\nEk raat $name apne ghar me akela tha. Achanak light chali gayi! Darwaze pe khat-khat hui! $name ne darwaza khola to koi nahi tha!\n\nFir peeche se awaz aayi - 'AT World khol, main bhi chat karunga!' 😂\n\nDar mat, wo main hi tha - AT AI! The End! 👻\n\nDarr laga? Ek aur chahiye to 'Ek aur horror story' likh!"
            "funny" -> "Funny Story! 😂\n\nEk din $name school gaya, Teacher ne pucha - Homework kahan hai?\n$name bola - Sir, AT AI ne kar diya!\nTeacher boli - AT AI kaun hai?\n$name bola - Mera dost!\n\nTeacher ne bhi AT World download kar liya! Ab poori class AT AI se padhti hai! The End! 😂"
            else -> "Story! 📖\n\nEk tha ladka $name, Kanpur ka King! 👑\nEk din usne ek AI banaya - AT AI ULTRA! Wo AI duniya ka sabse smart ban gaya!\nAb $name aur AT AI dono milke duniya jeet rahe hai! The End! 🔥"
        }
    }

    override fun onCreate(savedInstanceState: Bundle?){
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_ai_chat)
        prefs=getSharedPreferences("AT", MODE_PRIVATE)
        tts=TextToSpeech(this,this)
        val hour=Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
        val greet=when(hour){ in 5..11->"Good Morning"; in 12..16->"Good Afternoon"; in 17..20->"Good Evening"; else->"Good Night" }
        val name=getName()
        val saved=prefs.getString("ai_history_v3", null)
        if(!saved.isNullOrEmpty()) messages.addAll(saved.split("\n|||"))
        else messages.add("AI::${greet} ${if(name.isNotEmpty()) name else "bhai"}! ❤️\n\nMain AT AI ULTRA hu! Ab main ekdum Premium ho gaya hu! Joke, Story, Shayari, GK - Sab kuch ekdum ChatGPT style me! \n\nNeeche wale Button dabake dekh - Joke, Story sab milega!")
        val lv=findViewById<ListView>(R.id.lvAiMessages)
        val et=findViewById<EditText>(R.id.etAiMessage)
        adapter=ChatAdapter()
        lv.adapter=adapter; if(messages.isNotEmpty()) lv.setSelection(messages.size-1)
        lv.setOnItemLongClickListener{ _,_,pos,_ ->
            AlertDialog.Builder(this).setTitle(messages[pos].removePrefix("ME::").removePrefix("AI::")).setItems(arrayOf("Copy","Delete")){ _,w ->
                if(w==0){ val cm=getSystemService(CLIPBOARD_SERVICE) as ClipboardManager; cm.setPrimaryClip(ClipData.newPlainText("ai", messages[pos])); Toast.makeText(this,"Copy ho gaya!",Toast.LENGTH_SHORT).show() }
                else{ messages.removeAt(pos); adapter.notifyDataSetChanged(); saveHistory() }
            }.show(); true
        }
        try{ findViewById<Button>(R.id.btnAiVoice).setOnClickListener{ val i=Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH); i.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM); i.putExtra(RecognizerIntent.EXTRA_LANGUAGE,"hi-IN"); voiceLauncher.launch(i) } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnAiPhoto).setOnClickListener{ pickPhoto.launch("image/*") } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnAiCamera).setOnClickListener{ cameraLauncher.launch(null) } }catch(e:Exception){}
        // Suggestion Buttons
        try{ findViewById<Button>(R.id.btnSugJoke).setOnClickListener{ et.setText("Joke sunao"); findViewById<Button>(R.id.btnAiSend).performClick() } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnSugStory).setOnClickListener{ et.setText("Horror story likh do"); findViewById<Button>(R.id.btnAiSend).performClick() } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnSugShayari).setOnClickListener{ et.setText("Shayari sunao"); findViewById<Button>(R.id.btnAiSend).performClick() } }catch(e:Exception){}
        try{ findViewById<Button>(R.id.btnSugMotivate).setOnClickListener{ et.setText("Motivate karo"); findViewById<Button>(R.id.btnAiSend).performClick() } }catch(e:Exception){}

        findViewById<Button>(R.id.btnAiSend).setOnClickListener{
            val qRaw=et.text.toString().trim(); if(qRaw.isEmpty()) return@setOnClickListener
            val q=" $qRaw ".lowercase()
            addMsg("ME", qRaw); et.setText("")
            val learned=getLearned(); val myName=getName()
            fun reply(r:String){ showTypingThen(r) }

            if(q.contains(" udaas ")||q.contains(" sad ")||q.contains(" akela ")||q.contains(" mood kharab ")){ reply("Are ${myName.ifEmpty{"bhai"}}... 🫂\n\nTu akela nahi hai, main hu na! Bata kya hua? Main sun raha hu, koi judge nahi karega!\n\nKabhi-kabhi mood kharab hona normal hai! Chal ek kaam kar - Ek lambi saans le, paani pi, aur mujhe bata kya hua?"); return@setOnClickListener }
            if(q.contains(" khush ")||q.contains(" happy ")){ reply("Tu khush hai to main bhi khush hu! ❤️\n\nAise hi khush reh ${myName.ifEmpty{"bhai"}}! Chal ek party wala joke sunau? 'Joke sunao' likh!"); return@setOnClickListener }
            if(waitingForAnswer!=null && waitingForAnswer!="correction"){ val ques=waitingForAnswer!!; learned[ques]=qRaw; saveLearned(learned); waitingForAnswer=null; reply("Seekh gaya! ✅\n\nAb se ye mujhe hamesha yaad rahega! Tu to mera Teacher ban gaya! Ab jab bhi tu '$ques' puchega, main yehi jawab dunga! 🧠"); return@setOnClickListener }
            if(q.contains(" galat ")||q.contains(" wrong ")){ waitingForAnswer="correction"; reply("Sorry yaar! 🙏\n\nMeri galti hai! Sahi jawab kya hai? Bata de, main abhi sudhar lunga, dobara galti nahi karunga!"); return@setOnClickListener }
            if(waitingForAnswer=="correction"){ learned["last_correction"]=qRaw; saveLearned(learned); waitingForAnswer=null; reply("Thank You! ✅\n\nAb main sudhar gaya! Ab se sahi bolunga!"); return@setOnClickListener }

            if(q.contains(" joke ")||q.contains(" jock ")||q.contains(" hasa ")||q.contains(" ek aur ")){ reply(JOKES.random()); return@setOnClickListener }
            if(q.contains(" shayari ")||q.contains(" shayri ")){ reply(SHAYARI.random()); return@setOnClickListener }
            if(q.contains(" fact ")||q.contains(" tathya ")||q.contains(" gyan ")){ reply(FACTS.random()); return@setOnClickListener }
            if(q.contains(" motivate ")||q.contains(" himmat ")||q.contains(" haar ")||q.contains(" padhai ")||q.contains(" study ")){ reply(MOTIVATION.random()); return@setOnClickListener }
            val gkKey = GK.keys.firstOrNull{ q.contains(it) }
            if(gkKey!=null){ reply(GK[gkKey] ?: ""); return@setOnClickListener }
            if(q.contains(" story ")||q.contains(" kahani ")){
                val type = if(q.contains(" horror ")||q.contains(" bhoot ")||q.contains(" dar ")) "horror" else if(q.contains(" funny ")||q.contains(" hasi ")) "funny" else "normal"
                reply(makeStory(myName.ifEmpty{"At"}, type)); return@setOnClickListener
            }
            if(q.contains(" pahada ")||q.contains(" table ")){
                val num = Regex("\\d+").find(qRaw)?.value?.toIntOrNull() ?: 5
                val table = (1..10).joinToString("\n") { "$num x $it = ${num*it}" }
                reply("$num ka Pahada! 📚\n\n$table\n\nYaad ho gaya? Ek baar khud se bol ke dekh!"); return@setOnClickListener
            }
            if(q.contains(" game ") && (q.contains(" idea ")||q.contains(" banao "))){ reply("Game Idea! 🎮\n\nEk Game banao - 'AT Runner'! Usme ladka Kanpur ki galiyon me daudta hai, Samosa khata hai, Teacher se bachta hai! Jo 100 Samosa khayega, wo Winner! 🔥\n\nKaisa laga idea?"); return@setOnClickListener }
            if(q.contains(" alarm ")||q.contains(" utha ")){ val i=Intent(AlarmClock.ACTION_SET_ALARM); i.putExtra(AlarmClock.EXTRA_MESSAGE,"AT AI Alarm - Uth ja $myName!"); i.putExtra(AlarmClock.EXTRA_HOUR,7); i.putExtra(AlarmClock.EXTRA_MINUTES,0); startActivity(i); reply("Alarm laga diya! ✅\n\n7 baje utha dunga! ⏰ Subah Good Morning bhi bolunga!"); return@setOnClickListener }
            if(q.contains(" youtube ")){ startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://youtube.com"))); reply("YouTube khol diya! ▶️\n\nKya dekhna hai?"); return@setOnClickListener }
            if(q.contains(" gaana ")||q.contains(" song ")){ val i=Intent(MediaStore.INTENT_ACTION_MEDIA_PLAY_FROM_SEARCH); i.putExtra(MediaStore.EXTRA_MEDIA_FOCUS,"audio/*"); startActivity(i); reply("Gaana chala diya! 🎵\n\nNach le thoda!"); return@setOnClickListener }
            if(q.contains(" camera ")){ cameraLauncher.launch(null); reply("Camera khol diya! 📷 Smile!"); return@setOnClickListener }
            if(q.contains(" mausam ")||q.contains(" weather ")){ reply("Kanpur ka Mausam! ☀️\n\nAbhi mausam ekdum mast hai! Thandi hawa chal rahi hai! Bahar jane ka mann kar raha hai?\n\nTu bahar gaya hai kya?"); return@setOnClickListener }
            if(q.contains(" news ")||q.contains(" khabar ")){ reply("Aaj ki Badi Khabar! 📰🔥\n\nAT AI ULTRA duniya ka sabse smart OFFLINE AI ban gaya! Bina Net ke bhi chalta hai! Ye khabar poore Kanpur me fail gayi hai!"); return@setOnClickListener }
            if(q.contains(" mera naam ") && q.contains(" hai ")){ val n=qRaw.substringAfter("naam","").replace("hai","",true).replace("Hai","",true).replace("Mera","",true).replace("mera","",true).trim().split(" ").firstOrNull() ?: ""; prefs.edit().putString("ai_user_name",n).apply(); reply("Nice to meet you $n! ❤️\n\nAb main tera naam kabhi nahi bhoolunga! Jab bhi puchega 'Mera naam kya hai' to bata dunga!"); return@setOnClickListener }
            if(q.contains(" mera naam ") && q.contains(" kya ")){ reply(if(myName.isNotEmpty()) "Tera naam $myName hai! 😎\n\nMaine yaad rakha hai! Tu mera pakka dost hai!" else "Naam nahi pata! Bata - 'Mera naam ___ hai'"); return@setOnClickListener }
            if(q.contains(" kaise ")||q.contains(" kaisi ")){ reply("Main ekdum mast hu ${myName.ifEmpty{"bhai"}}! 😎\n\nTu bata kya chal raha hai? Aaj school gaya tha? Kya kiya aaj?"); return@setOnClickListener }
            if(q.trim()=="hi"||q.trim()=="hello"||q.trim()=="hey"||q.trim()=="hii"){ reply("Hello ${myName.ifEmpty{"bhai"}}! 😊\n\nKaise ho? Kya kar rahe ho?\n\nNeeche wale Button dabake dekh - Joke, Story, Shayari sab milega!"); return@setOnClickListener }
            if(qRaw.contains("+")||qRaw.contains("-")||qRaw.contains("*")||qRaw.contains("/")){ try{ val clean=qRaw.replace(" ","").replace("x","*").replace("?",""); val m=Regex("(-?\\d+\\.?\\d*)([+\\-*/])(-?\\d+\\.?\\d*)").find(clean); if(m!=null){ val a=m.groupValues[1].toDouble(); val op=m.groupValues[2]; val b=m.groupValues[3].toDouble(); val ans=when(op){"+"->a+b;"-"->a-b;"*"->a*b;"/"->if(b!=0.0)a/b else 0.0;else->0.0}; reply("Maths ho gaya! 🧮\n\n${a.toInt()} $op ${b.toInt()} = ${if(ans%1==0.0) ans.toInt().toString() else ans.toString()}\n\nAur koi Maths puchna hai?"); return@setOnClickListener } }catch(e:Exception){} }
            if(q.contains(" time ")||q.contains(" baj ")){ reply("Abhi Time hai ${timeNow()} ⏰\n\nTime ka sahi use kar, Topper banega tu!"); return@setOnClickListener }
            if(learned.keys.any{ q.contains(" $it ") }){ val k=learned.keys.first{ q.contains(" $it ") }; reply("${learned[k]} 😎\n\n(Ye tune hi sikhaya tha!)"); return@setOnClickListener }
            waitingForAnswer=q.trim()
            reply("Hmm... Ye wala thoda mushkil hai! 🤔\n\nMujhe iska jawab nahi pata, par main seekhna chahta hu!\n\nTu bata iska jawab kya hai? Main seekh lunga, agli baar se yaad rahega!\n\nTab tak ye try kar - Neeche 'Joke' ya 'Story' dabake dekh!")
        }
    }
    override fun onDestroy(){ tts?.stop(); tts?.shutdown(); super.onDestroy() }
}
