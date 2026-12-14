// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using System.Threading.Tasks;
using Microsoft.Win32;

namespace MultiHearSetup
{
    sealed class SetupWindow : Window
    {
        readonly SetupBackend backend;
        readonly FontFamily inter;
        readonly bool motion;
        Installation installed;
        string page = "home", path = SetupBackend.SuggestedPath, failure, progressKey;
        bool turkish, dark, busy, shortcuts = true, startup;
        Job lastJob;
        Color background, ink, muted, surface, accent;
        Border frame;
        TextBlock stepStatus;

        internal SetupWindow(SetupBackend backend, bool turkish, bool dark)
        {
            this.backend = backend;
            this.turkish = turkish;
            this.dark = dark;
            motion = SystemParameters.ClientAreaAnimation && !SystemParameters.HighContrast;
            try { inter = backend.LoadFonts(); }
            catch (Exception) { inter = new FontFamily("Segoe UI"); }
            FontFamily = inter;
            Icon = SetupArt.IconSource;
            WindowStyle = WindowStyle.None;
            AllowsTransparency = true;
            Background = Brushes.Transparent;
            ResizeMode = ResizeMode.NoResize;
            Width = Math.Min(740, SystemParameters.WorkArea.Width - 30);
            SizeToContent = SizeToContent.Height;
            MaxHeight = SystemParameters.WorkArea.Height - 24;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            Closing += OnClosing;
            PreviewKeyDown += delegate(object _, KeyEventArgs e) {
                if (busy || e.Key != Key.Escape) return;
                if (page == "home" || page == "done") Close(); else Go("home");
                e.Handled = true;
            };
            OpenHome();
        }

        string T(string key) { return Text.Get(key, turkish); }
        static Brush B(Color c) { return new SolidColorBrush(c); }
        static Color C(string c) { return (Color)ColorConverter.ConvertFromString(c); }

        void OnClosing(object sender, CancelEventArgs e) { e.Cancel = busy; }

        void OpenHome()
        {
            try { installed = SetupBackend.Find(); Go("home"); }
            catch (Exception error) { failure = error.Message; Go("error"); }
        }

        void Go(string destination)
        {
            page = destination;
            Render();
        }

        void Render()
        {
            Title = T("title");
            background = dark ? C("#17191C") : C("#F6F7F9");
            ink = dark ? C("#F5F6F7") : C("#17191C");
            muted = dark ? C("#BFC4CB") : C("#555D67");
            surface = dark ? C("#32353A") : C("#E4E7EB");
            accent = dark ? C("#D5D9DF") : C("#3B434D");
            if (SystemParameters.HighContrast)
            {
                background = SystemColors.WindowColor;
                ink = muted = SystemColors.WindowTextColor;
                surface = SystemColors.ControlColor;
                accent = SystemColors.HighlightColor;
            }
            frame = new Border {
                Background = B(background), BorderBrush = B(surface),
                BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(23),
                SnapsToDevicePixels = true
            };
            var layout = new DockPanel();
            frame.Child = layout;
            Content = frame;

            var chrome = new DockPanel { Margin = new Thickness(22, 12, 12, 0) };
            DockPanel.SetDock(chrome, Dock.Top);
            layout.Children.Add(chrome);
            chrome.MouseLeftButtonDown += delegate(object sender, MouseButtonEventArgs args) {
                if (!args.Handled && args.ButtonState == MouseButtonState.Pressed) DragMove();
            };
            var controls = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
            DockPanel.SetDock(controls, Dock.Right);
            chrome.Children.Add(controls);
            controls.Children.Add(Button(turkish ? "EN" : "TR", "language", false, delegate { turkish = !turkish; Render(); }, T("language")));
            controls.Children.Add(Button(T("license"), "license", false, ShowLicense));
            controls.Children.Add(Button(dark ? "☀" : "◐", "appearance", false, delegate { dark = !dark; Render(); }, T("appearance")));
            Button close = Button("×", "close", false, Close, T("close"));
            close.IsEnabled = !busy;
            controls.Children.Add(close);
            chrome.Children.Add(Label("MultiHear", 14, ink, true, TextAlignment.Left));

            var content = new StackPanel { Margin = new Thickness(32, 0, 32, 25) };
            var scroll = new ScrollViewer { Content = content, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = Math.Max(300, MaxHeight - 70) };
            layout.Children.Add(scroll);
            content.Children.Add(new SetupArt(Scene(), ink, surface, accent, motion));

            if (page == "home")
            {
                if (installed == null)
                {
                    Head(content, "welcome", T("welcomeBody"));
                    Bar(content, Button(T("continue"), "continue", true, delegate { Go("location"); }),
                        Button(T("cancel"), "cancel", false, Close));
                    if (SetupBackend.HasSavedData())
                        Bar(content, Button(T("removeData"), "cleanup-only", false, delegate { Go("confirm"); }));
                }
                else
                {
                    int order = SetupBackend.VersionOrder(installed.Version);
                    Head(content, "maintenance", String.Format(T("versions"), installed.Version, BuildInfo.Version));
                    if (order <= 0)
                    {
                        var buttons = new WrapPanel { HorizontalAlignment = HorizontalAlignment.Center };
                        content.Children.Add(buttons);
                        buttons.Children.Add(Button(T(order == 0 ? "reinstall" : "update"), "update", true, delegate { Begin(Job.Update); }));
                        if (order == 0)
                            buttons.Children.Add(Button(T("repair"), "repair", false, delegate { Begin(Job.Repair); }));
                        buttons.Children.Add(Button(T("uninstall"), "uninstall", false, delegate { Go("remove"); }));
                        if (order == 0) Body(content, T("repairHelp"));
                    }
                    else
                    {
                        Body(content, T("newer"));
                        Bar(content, Button(T("uninstall"), "uninstall", false, delegate { Go("remove"); }));
                    }
                }
            }
            else if (page == "location")
            {
                Head(content, "location", T("locationBody"));
                var row = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
                var browse = Button(T("browse"), "browse", false, Browse);
                DockPanel.SetDock(browse, Dock.Right);
                row.Children.Add(browse);
                var input = new TextBox { Text = path, Padding = new Thickness(10, 8, 10, 8),
                    Background = B(surface), Foreground = B(ink), BorderBrush = B(surface),
                    VerticalContentAlignment = VerticalAlignment.Center };
                AutomationProperties.SetAutomationId(input, "install-path");
                AutomationProperties.SetName(input, T("location"));
                input.TextChanged += delegate { path = input.Text; };
                row.Children.Add(input);
                content.Children.Add(row);
                content.Children.Add(Option("shortcuts", shortcuts, delegate(bool selected) { shortcuts = selected; }));
                content.Children.Add(Option("startup", startup, delegate(bool selected) { startup = selected; }));
                Bar(content, Button(T("install"), "install", true, delegate { Begin(Job.Install); }),
                    Button(T("back"), "back", false, delegate { Go("home"); }));
            }
            else if (page == "remove")
            {
                Head(content, "removeTitle", T("removeBody"));
                Bar(content, Button(T("standard"), "standard-remove", true, delegate { Begin(Job.Remove); }),
                    Button(T("complete"), "complete-remove", false, delegate { Go("confirm"); }),
                    Button(T("back"), "back", false, delegate { Go("home"); }));
            }
            else if (page == "confirm")
            {
                Head(content, "confirmClean", T("cleanBody"));
                Body(content, T("cleanShared"));
                Bar(content, Button(T("cancel"), "cancel-clean", false, delegate { Go(installed == null ? "home" : "remove"); }),
                    Button(T("delete"), "confirm-delete", false, delegate { Begin(installed == null ? Job.Cleanup : Job.CleanRemove); }));
            }
            else if (page == "working")
            {
                stepStatus = Label(T(progressKey), 32, ink, true, TextAlignment.Center);
                AutomationProperties.SetAutomationId(stepStatus, "operation-status");
                AutomationProperties.SetLiveSetting(stepStatus, AutomationLiveSetting.Polite);
                content.Children.Add(stepStatus);
                var progress = new ProgressBar { IsIndeterminate = motion, Height = 7,
                    Background = B(surface), Foreground = B(accent), Margin = new Thickness(72, 16, 72, 15) };
                if (motion) content.Children.Add(progress);
                Body(content, T("setupRunning"));
            }
            else if (page == "done")
            {
                bool removed = lastJob == Job.Remove || lastJob == Job.CleanRemove || lastJob == Job.Cleanup;
                Head(content, removed ? "removed" : "ready", T(removed ? (lastJob == Job.Remove ? "preserved" : "cleared") : "readyBody"));
                var finish = new WrapPanel { HorizontalAlignment = HorizontalAlignment.Center };
                if (!removed) finish.Children.Add(Button(T("launch"), "launch", true, Launch));
                finish.Children.Add(Button(T("done"), "done", removed, Close));
                content.Children.Add(finish);
            }
            else
            {
                Head(content, "error", T("errorBody"));
                Body(content, failure);
                Bar(content, Button(T("retry"), "retry", true, OpenHome));
            }

            if (motion)
                content.BeginAnimation(OpacityProperty, new DoubleAnimation(.55, 1, TimeSpan.FromMilliseconds(240)) {
                    EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseOut }
                });
        }

        string Scene()
        {
            if (page == "done") return "complete";
            if (page == "confirm" || page == "remove") return "remove";
            if (page == "working")
            {
                if (lastJob == Job.Repair) return "repair";
                if (lastJob == Job.Update) return "update";
                if (lastJob == Job.Remove || lastJob == Job.CleanRemove || lastJob == Job.Cleanup) return "remove";
            }
            if (page == "home" && installed != null) return "update";
            return "install";
        }

        void Browse()
        {
            using (var dialog = new System.Windows.Forms.FolderBrowserDialog())
            {
                dialog.Description = T("locationBody");
                if (System.IO.Directory.Exists(path)) dialog.SelectedPath = path;
                if (dialog.ShowDialog() == System.Windows.Forms.DialogResult.OK)
                {
                    path = dialog.SelectedPath;
                    Render();
                }
            }
        }

        void ShowLicense()
        {
            var assembly = Assembly.GetExecutingAssembly();
            using (var license = new StreamReader(assembly.GetManifestResourceStream("MultiHear.LICENSE")))
            using (var exceptionNotice = new StreamReader(assembly.GetManifestResourceStream("MultiHear.LICENSE-EXCEPTION")))
            {
                var text = new TextBox {
                    Text = T("licenseSummary") + "\r\n\r\n" + license.ReadToEnd() + "\r\n\r\n" + exceptionNotice.ReadToEnd(),
                    IsReadOnly = true, TextWrapping = TextWrapping.Wrap,
                    VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Margin = new Thickness(12)
                };
                var dialog = new Window {
                    Title = T("license") + " · GNU GPL-3.0-only", Owner = this, Content = text,
                    Width = 640, Height = 470, WindowStartupLocation = WindowStartupLocation.CenterOwner,
                    FontFamily = inter, ShowInTaskbar = false
                };
                dialog.ShowDialog();
            }
        }

        async void Begin(Job job)
        {
            if (busy) return;
            if (job == Job.Install)
            {
                try { path = SetupBackend.ValidateNewPath(path); }
                catch (Exception error) { failure = error.Message; Go("error"); return; }
            }
            busy = true;
            lastJob = job;
            progressKey = "preparing";
            Go("working");
            try
            {
                await Task.Run(() => backend.Run(job, path, shortcuts, startup, stage => Dispatcher.Invoke(delegate {
                    progressKey = stage;
                    if (stepStatus != null) stepStatus.Text = T(stage);
                }, DispatcherPriority.Normal)));
                busy = false;
                Go("done");
            }
            catch (Exception error)
            {
                busy = false;
                failure = error.Message;
                Go("error");
            }
        }

        void Launch()
        {
            try
            {
                var app = SetupBackend.Find();
                if (app == null) throw new InvalidOperationException("Windows does not report an installed MultiHear executable.");
                Process.Start(new ProcessStartInfo(app.Executable) { UseShellExecute = false });
                Close();
            }
            catch (Exception error) { failure = error.Message; Go("error"); }
        }

        TextBlock Label(string text, double size, Color color, bool semibold, TextAlignment alignment)
        {
            return new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap, TextAlignment = alignment,
                FontSize = size, Foreground = B(color), FontWeight = semibold ? FontWeights.SemiBold : FontWeights.Normal,
                VerticalAlignment = VerticalAlignment.Center };
        }

        void Head(StackPanel content, string title, string subtitle)
        {
            var headline = Label(T(title), 32, ink, true, TextAlignment.Center);
            AutomationProperties.SetAutomationId(headline, "page-heading");
            content.Children.Add(headline);
            Body(content, subtitle);
        }

        void Body(StackPanel parent, string text)
        {
            var label = Label(text, 14, muted, false, TextAlignment.Center);
            label.Margin = new Thickness(0, 8, 0, 13);
            label.MaxWidth = 570;
            parent.Children.Add(label);
        }

        CheckBox Option(string key, bool selected, Action<bool> update)
        {
            var item = new CheckBox { Content = T(key), IsChecked = selected, Foreground = B(ink),
                Margin = new Thickness(0, 5, 0, 5) };
            AutomationProperties.SetAutomationId(item, key);
            item.Checked += delegate { update(true); };
            item.Unchecked += delegate { update(false); };
            return item;
        }

        void Bar(StackPanel parent, params Button[] items)
        {
            var bar = new WrapPanel { HorizontalAlignment = HorizontalAlignment.Center };
            foreach (var item in items) bar.Children.Add(item);
            parent.Children.Add(bar);
        }

        Button Button(string caption, string id, bool primary, Action action, string accessible = null)
        {
            var button = new Button { Content = caption, Padding = new Thickness(17, 8, 17, 8),
                MinHeight = 35, Margin = new Thickness(4), FontWeight = primary ? FontWeights.SemiBold : FontWeights.Normal,
                Foreground = B(primary ? (dark ? C("#111214") : Colors.White) : ink),
                Background = B(primary ? accent : surface), BorderThickness = new Thickness(1),
                BorderBrush = B(primary ? accent : BBlend(surface, ink)), Cursor = Cursors.Hand };
            if (SystemParameters.HighContrast) button.Foreground = B(primary ? SystemColors.HighlightTextColor : ink);
            var template = new ControlTemplate(typeof(Button));
            var outer = new FrameworkElementFactory(typeof(Border), "surface");
            outer.SetValue(Border.CornerRadiusProperty, new CornerRadius(18));
            outer.SetBinding(Border.BackgroundProperty, new System.Windows.Data.Binding("Background") { RelativeSource = System.Windows.Data.RelativeSource.TemplatedParent });
            outer.SetBinding(Border.BorderBrushProperty, new System.Windows.Data.Binding("BorderBrush") { RelativeSource = System.Windows.Data.RelativeSource.TemplatedParent });
            outer.SetValue(Border.BorderThicknessProperty, new Thickness(1));
            var presenter = new FrameworkElementFactory(typeof(ContentPresenter));
            presenter.SetValue(FrameworkElement.HorizontalAlignmentProperty, HorizontalAlignment.Center);
            presenter.SetValue(FrameworkElement.VerticalAlignmentProperty, VerticalAlignment.Center);
            presenter.SetBinding(FrameworkElement.MarginProperty, new System.Windows.Data.Binding("Padding") { RelativeSource = System.Windows.Data.RelativeSource.TemplatedParent });
            outer.AppendChild(presenter);
            template.VisualTree = outer;
            var hover = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hover.Setters.Add(new Setter(UIElement.OpacityProperty, .82, "surface"));
            template.Triggers.Add(hover);
            var focused = new Trigger { Property = UIElement.IsKeyboardFocusedProperty, Value = true };
            focused.Setters.Add(new Setter(Border.BorderBrushProperty, B(ink), "surface"));
            focused.Setters.Add(new Setter(Border.BorderThicknessProperty, new Thickness(2), "surface"));
            template.Triggers.Add(focused);
            var disabled = new Trigger { Property = UIElement.IsEnabledProperty, Value = false };
            disabled.Setters.Add(new Setter(UIElement.OpacityProperty, .4, "surface"));
            template.Triggers.Add(disabled);
            button.Template = template;
            AutomationProperties.SetName(button, accessible ?? caption);
            AutomationProperties.SetAutomationId(button, id);
            button.Click += delegate { action(); };
            return button;
        }

        static Color BBlend(Color from, Color to)
        {
            return Color.FromRgb((byte)((from.R * 5 + to.R) / 6), (byte)((from.G * 5 + to.G) / 6), (byte)((from.B * 5 + to.B) / 6));
        }

        [STAThread]
        static int Main(string[] args)
        {
            using (var backend = new SetupBackend())
            {
                if (Array.Exists(args, value => String.Equals(value, "/S", StringComparison.OrdinalIgnoreCase)))
                {
                    string full = Environment.CommandLine.TrimStart();
                    int start = full.StartsWith("\"", StringComparison.Ordinal) ? full.IndexOf('"', 1) + 1 : full.IndexOf(' ');
                    try { return backend.ForwardSilent(start > 0 ? full.Substring(start).TrimStart() : "/S"); }
                    catch (Exception) { return 1; }
                }
                bool turkish = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "tr";
                if (Array.Exists(args, value => value == "--tr")) turkish = true;
                if (Array.Exists(args, value => value == "--en")) turkish = false;
                bool dark = false;
                using (RegistryKey theme = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"))
                    if (theme != null) dark = (theme.GetValue("AppsUseLightTheme") as int?) == 0;
                var application = new Application();
                return application.Run(new SetupWindow(backend, turkish, dark));
            }
        }
    }
}
