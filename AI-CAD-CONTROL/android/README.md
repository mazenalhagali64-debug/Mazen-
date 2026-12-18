# Android wrapper (experimental)

هذا مجلد مشروع Android أصلي يغلّف واجهة AI CAD CONTROL داخل WebView ويضيف تكامل ملفات عبر Android Intents.

## ما يفعله
- يتيح لتطبيق آخر إرسال ملف DXF إلى AI CAD CONTROL عبر `ACTION_VIEW` أو `ACTION_SEND` إذا أعلن التطبيق المرسل نوع MIME مدعومًا.
- يقرأ DXF الوارد من `ContentResolver` ثم يمرره إلى مستورد DXF الحالي.
- يرسل الرسم الحالي إلى قائمة مشاركة Android باستخدام `ACTION_SEND` و`FileProvider`؛ يمكن اختيار DWG FastView إذا ظهر ضمن التطبيقات المستقبلة على الجهاز.
- يقيّد استقبال الملفات النصية إلى 15 MB ويقبل امتداد `.dxf` فقط.

## ما لا يفعله
- لا ينشئ اتصالًا دائمًا أو handshake مع DWG FastView.
- لا يتحكم بأدوات AutoCAD أو يقرأ حالة التطبيق.
- لا يستورد DWG؛ هذا يحتاج محرك DWG/SDK مرخصًا أو تدفقًا منفصلًا.
- ظهور DWG FastView في قائمة المشاركة يعتمد على إصدار التطبيق وإعلانات Android intent filters على الجهاز؛ لم يتم تأكيد ذلك على جهاز فعلي بعد.

## البناء
افتح هذا المجلد في Android Studio مع تثبيت Android SDK 35 وJDK 17، ثم نفّذ Build APK. لم يُنتج APK من هذه البيئة ولم يتم اختبار التطبيق على هاتف فعلي.
