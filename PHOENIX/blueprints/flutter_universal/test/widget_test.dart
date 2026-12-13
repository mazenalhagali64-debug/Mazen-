import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:phoenix_universal_app/main.dart';

void main() {
  testWidgets('PHOENIX starter renders its home screen', (tester) async {
    await tester.pumpWidget(const PhoenixStarterApp());

    expect(find.text('My PHOENIX App'), findsOneWidget);
    expect(find.text('Your idea starts here'), findsOneWidget);
    expect(find.text('Test application'), findsOneWidget);
  });

  testWidgets('test action confirms the app is running', (tester) async {
    await tester.pumpWidget(const PhoenixStarterApp());
    await tester.tap(find.text('Test application'));
    await tester.pump();

    expect(find.text('Your app is running.'), findsOneWidget);
  });
}
