// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
using System;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;

namespace MultiHearSetup
{
    sealed class SetupArt : FrameworkElement
    {
        internal static readonly DependencyProperty PhaseProperty = DependencyProperty.Register(
            "Phase", typeof(double), typeof(SetupArt), new FrameworkPropertyMetadata(1.0, FrameworkPropertyMetadataOptions.AffectsRender));
        static readonly BitmapSource BrandIcon = LoadBrandIcon();

        static BitmapSource LoadBrandIcon()
        {
            using (var stream = typeof(SetupArt).Assembly.GetManifestResourceStream("MultiHear.Icon.png"))
            {
                var image = BitmapFrame.Create(stream, BitmapCreateOptions.None, BitmapCacheOption.OnLoad);
                image.Freeze();
                return image;
            }
        }

        internal static ImageSource IconSource { get { return BrandIcon; } }

        readonly string scene;
        readonly Color fore, pane, accent;

        internal SetupArt(string scene, Color fore, Color pane, Color accent, bool motion)
        {
            this.scene = scene;
            this.fore = fore;
            this.pane = pane;
            this.accent = accent;
            Height = 207;
            IsHitTestVisible = false;
            if (motion)
                BeginAnimation(PhaseProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(920)) {
                    EasingFunction = new BackEase { Amplitude = 0.25, EasingMode = EasingMode.EaseOut }
                });
        }

        static SolidColorBrush Brush(Color color, byte alpha)
        {
            return new SolidColorBrush(Color.FromArgb(alpha, color.R, color.G, color.B));
        }
        static Pen Line(Color color, byte alpha, double width) { return new Pen(Brush(color, alpha), width); }
        static Geometry Path(string shape) { return Geometry.Parse(shape); }
        void Panel(DrawingContext c, double x, double y, double width, double height, int round)
        {
            var glass = new LinearGradientBrush(Color.FromArgb(180, pane.R, pane.G, pane.B),
                Color.FromArgb(30, pane.R, pane.G, pane.B), 65);
            c.DrawRoundedRectangle(glass, Line(fore, 100, 1), new Rect(x, y, width, height), round, round);
        }
        void Stroke(DrawingContext c, string shape, bool highlighted)
        {
            var pen = Line(highlighted ? accent : fore, 205, highlighted ? 3 : 2.1);
            pen.StartLineCap = pen.EndLineCap = PenLineCap.Round;
            pen.LineJoin = PenLineJoin.Round;
            c.DrawGeometry(null, pen, Path(shape));
        }

        protected override void OnRender(DrawingContext dc)
        {
            base.OnRender(dc);
            double scale = Math.Min(ActualWidth / 560, ActualHeight / 207);
            if (scale <= 0) return;
            double phase = (double)GetValue(PhaseProperty);
            dc.PushTransform(new TranslateTransform((ActualWidth - 560 * scale) / 2, 0));
            dc.PushTransform(new ScaleTransform(scale, scale));
            var aura = new RadialGradientBrush(Brush(accent, 52).Color, Brush(accent, 0).Color);
            dc.DrawEllipse(aura, null, new Point(280, 105), 243, 100);
            dc.PushOpacity(Math.Max(0, Math.Min(1, phase * 0.6 + 0.4)));

            if (scene == "update")
            {
                dc.PushTransform(new RotateTransform(-13 * phase, 240, 112));
                Panel(dc, 145, 58, 166, 107, 20);
                dc.Pop();
                dc.PushTransform(new TranslateTransform((1 - phase) * 31, 0));
                Panel(dc, 233, 42, 180, 114, 22);
                Stroke(dc, "M258,121 H388 M288,81 H354 M347,73 L355,81 347,89", true);
                dc.Pop();
            }
            else if (scene == "repair")
            {
                Panel(dc, 188, 46, 184, 109, 24);
                dc.PushTransform(new RotateTransform((1 - phase) * -50, 280, 104));
                Stroke(dc, "M251,96 A30,30 0 0 1 307,93 L306,78 M307,93 L291,91 M309,111 A30,30 0 0 1 253,115 L254,131 M253,115 L268,117", true);
                dc.Pop();
            }
            else if (scene == "remove")
            {
                Panel(dc, 108, 63, 148, 94, 16);
                Panel(dc, 326, 63, 126, 94, 16);
                Stroke(dc, "M133,88 H226 M133,104 H206 M133,120 H215 M264,111 H309 M301,103 L309,111 301,119", false);
                dc.PushTransform(new TranslateTransform(0, (1 - phase) * -17));
                Stroke(dc, "M372,92 H407 M379,92 L382,130 H397 L400,92 M383,86 H396", true);
                dc.Pop();
            }
            else if (scene == "complete")
            {
                dc.DrawEllipse(null, Line(accent, 80, 1.1), new Point(280, 103), 105 * phase, 69 * phase);
                dc.DrawEllipse(null, Line(accent, 101, 1.1), new Point(280, 103), 128 * phase, 85 * phase);
                Panel(dc, 220, 43, 120, 120, 60);
                Stroke(dc, "M251,103 L272,123 310,82", true);
            }
            else
            {
                Stroke(dc, "M98,147 C167,205 381,184 455,89 C483,35 351,19 238,55 C136,88 112,149 161,161", false);
                dc.PushTransform(new TranslateTransform(0, (1 - phase) * 20));
                Panel(dc, 215, 34, 130, 130, 34);
                dc.DrawImage(BrandIcon, new Rect(227, 46, 106, 106));
                dc.Pop();
            }
            dc.Pop();
            dc.Pop();
            dc.Pop();
        }
    }
}
