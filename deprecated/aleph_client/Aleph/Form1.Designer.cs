namespace Aleph
{
    partial class AlephUI
    {
        /// <summary>
        /// Required designer variable.
        /// </summary>
        private System.ComponentModel.IContainer components = null;

        /// <summary>
        /// Clean up any resources being used.
        /// </summary>
        /// <param name="disposing">true if managed resources should be disposed; otherwise, false.</param>
        protected override void Dispose(bool disposing)
        {
            if (disposing && (components != null))
            {
                components.Dispose();
            }
            base.Dispose(disposing);
        }

        #region Windows Form Designer generated code

        /// <summary>
        /// Required method for Designer support - do not modify
        /// the contents of this method with the code editor.
        /// </summary>
        private void InitializeComponent()
        {
            System.ComponentModel.ComponentResourceManager resources = new System.ComponentModel.ComponentResourceManager(typeof(AlephUI));
            this.checkBox1 = new System.Windows.Forms.CheckBox();
            this.localWebServer = new System.ComponentModel.BackgroundWorker();
            this.panel1 = new System.Windows.Forms.Panel();
            this.showNames = new System.Windows.Forms.CheckBox();
            this.green = new System.Windows.Forms.NumericUpDown();
            this.blue = new System.Windows.Forms.NumericUpDown();
            this.red = new System.Windows.Forms.NumericUpDown();
            this.label2 = new System.Windows.Forms.Label();
            this.label1 = new System.Windows.Forms.Label();
            this.panel2 = new System.Windows.Forms.Panel();
            this.label3 = new System.Windows.Forms.Label();
            this.panel3 = new System.Windows.Forms.Panel();
            this.panel4 = new System.Windows.Forms.Panel();
            this.alpha = new System.Windows.Forms.NumericUpDown();
            this.panel1.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)(this.green)).BeginInit();
            ((System.ComponentModel.ISupportInitialize)(this.blue)).BeginInit();
            ((System.ComponentModel.ISupportInitialize)(this.red)).BeginInit();
            this.panel2.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)(this.alpha)).BeginInit();
            this.SuspendLayout();
            // 
            // checkBox1
            // 
            this.checkBox1.AutoSize = true;
            this.checkBox1.Font = new System.Drawing.Font("Microsoft Sans Serif", 14.25F, System.Drawing.FontStyle.Regular, System.Drawing.GraphicsUnit.Point, ((byte)(0)));
            this.checkBox1.ForeColor = System.Drawing.SystemColors.ControlLightLight;
            this.checkBox1.Location = new System.Drawing.Point(12, 12);
            this.checkBox1.Name = "checkBox1";
            this.checkBox1.Size = new System.Drawing.Size(146, 28);
            this.checkBox1.TabIndex = 0;
            this.checkBox1.Text = "Show Overlay";
            this.checkBox1.UseVisualStyleBackColor = true;
            this.checkBox1.CheckedChanged += new System.EventHandler(this.checkBox1_CheckedChanged);
            // 
            // panel1
            // 
            this.panel1.BackColor = System.Drawing.SystemColors.ControlDark;
            this.panel1.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.panel1.Controls.Add(this.alpha);
            this.panel1.Controls.Add(this.panel3);
            this.panel1.Controls.Add(this.showNames);
            this.panel1.Controls.Add(this.green);
            this.panel1.Controls.Add(this.blue);
            this.panel1.Controls.Add(this.red);
            this.panel1.Controls.Add(this.label2);
            this.panel1.Controls.Add(this.label1);
            this.panel1.Location = new System.Drawing.Point(12, 46);
            this.panel1.Name = "panel1";
            this.panel1.Size = new System.Drawing.Size(260, 154);
            this.panel1.TabIndex = 1;
            // 
            // showNames
            // 
            this.showNames.AutoSize = true;
            this.showNames.Checked = true;
            this.showNames.CheckState = System.Windows.Forms.CheckState.Checked;
            this.showNames.Font = new System.Drawing.Font("Microsoft Sans Serif", 9.75F, System.Drawing.FontStyle.Regular, System.Drawing.GraphicsUnit.Point, ((byte)(0)));
            this.showNames.ForeColor = System.Drawing.SystemColors.ControlLightLight;
            this.showNames.Location = new System.Drawing.Point(13, 51);
            this.showNames.Name = "showNames";
            this.showNames.Size = new System.Drawing.Size(128, 20);
            this.showNames.TabIndex = 2;
            this.showNames.Text = "Show Names (N)";
            this.showNames.UseVisualStyleBackColor = true;
            this.showNames.CheckedChanged += new System.EventHandler(this.showNames_CheckedChanged);
            // 
            // green
            // 
            this.green.ForeColor = System.Drawing.Color.Green;
            this.green.Increment = new decimal(new int[] {
            5,
            0,
            0,
            0});
            this.green.Location = new System.Drawing.Point(72, 112);
            this.green.Maximum = new decimal(new int[] {
            255,
            0,
            0,
            0});
            this.green.Name = "green";
            this.green.Size = new System.Drawing.Size(45, 20);
            this.green.TabIndex = 8;
            this.green.TextAlign = System.Windows.Forms.HorizontalAlignment.Right;
            this.green.UpDownAlign = System.Windows.Forms.LeftRightAlignment.Left;
            this.green.ValueChanged += new System.EventHandler(this.green_ValueChanged);
            // 
            // blue
            // 
            this.blue.ForeColor = System.Drawing.Color.Blue;
            this.blue.Increment = new decimal(new int[] {
            5,
            0,
            0,
            0});
            this.blue.Location = new System.Drawing.Point(136, 112);
            this.blue.Maximum = new decimal(new int[] {
            255,
            0,
            0,
            0});
            this.blue.Name = "blue";
            this.blue.Size = new System.Drawing.Size(45, 20);
            this.blue.TabIndex = 7;
            this.blue.TextAlign = System.Windows.Forms.HorizontalAlignment.Right;
            this.blue.UpDownAlign = System.Windows.Forms.LeftRightAlignment.Left;
            this.blue.ValueChanged += new System.EventHandler(this.blue_ValueChanged);
            // 
            // red
            // 
            this.red.ForeColor = System.Drawing.Color.Red;
            this.red.Increment = new decimal(new int[] {
            5,
            0,
            0,
            0});
            this.red.Location = new System.Drawing.Point(13, 112);
            this.red.Maximum = new decimal(new int[] {
            255,
            0,
            0,
            0});
            this.red.Name = "red";
            this.red.Size = new System.Drawing.Size(45, 20);
            this.red.TabIndex = 6;
            this.red.TextAlign = System.Windows.Forms.HorizontalAlignment.Right;
            this.red.UpDownAlign = System.Windows.Forms.LeftRightAlignment.Left;
            this.red.Value = new decimal(new int[] {
            255,
            0,
            0,
            0});
            this.red.ValueChanged += new System.EventHandler(this.red_ValueChanged);
            // 
            // label2
            // 
            this.label2.AutoSize = true;
            this.label2.Font = new System.Drawing.Font("Microsoft Sans Serif", 11.25F, System.Drawing.FontStyle.Regular, System.Drawing.GraphicsUnit.Point, ((byte)(0)));
            this.label2.ForeColor = System.Drawing.SystemColors.ControlLightLight;
            this.label2.Location = new System.Drawing.Point(10, 81);
            this.label2.Name = "label2";
            this.label2.Size = new System.Drawing.Size(105, 18);
            this.label2.TabIndex = 4;
            this.label2.Text = "Highlight Color";
            this.label2.TextAlign = System.Drawing.ContentAlignment.TopCenter;
            // 
            // label1
            // 
            this.label1.Anchor = System.Windows.Forms.AnchorStyles.Top;
            this.label1.AutoSize = true;
            this.label1.Font = new System.Drawing.Font("Segoe UI Semibold", 14.25F, System.Drawing.FontStyle.Bold, System.Drawing.GraphicsUnit.Point, ((byte)(0)));
            this.label1.ForeColor = System.Drawing.SystemColors.ControlLightLight;
            this.label1.Location = new System.Drawing.Point(8, 9);
            this.label1.Name = "label1";
            this.label1.Size = new System.Drawing.Size(152, 25);
            this.label1.TabIndex = 0;
            this.label1.Text = "Overlay Settings";
            // 
            // panel2
            // 
            this.panel2.BackColor = System.Drawing.SystemColors.ControlDark;
            this.panel2.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.panel2.Controls.Add(this.panel4);
            this.panel2.Controls.Add(this.label3);
            this.panel2.Location = new System.Drawing.Point(12, 216);
            this.panel2.Name = "panel2";
            this.panel2.Size = new System.Drawing.Size(259, 213);
            this.panel2.TabIndex = 2;
            // 
            // label3
            // 
            this.label3.Anchor = System.Windows.Forms.AnchorStyles.Top;
            this.label3.AutoSize = true;
            this.label3.Font = new System.Drawing.Font("Segoe UI Semibold", 14.25F, System.Drawing.FontStyle.Bold, System.Drawing.GraphicsUnit.Point, ((byte)(0)));
            this.label3.ForeColor = System.Drawing.SystemColors.ControlLightLight;
            this.label3.Location = new System.Drawing.Point(10, 9);
            this.label3.Name = "label3";
            this.label3.Size = new System.Drawing.Size(150, 25);
            this.label3.TabIndex = 9;
            this.label3.Text = "Aimbot Settings";
            // 
            // panel3
            // 
            this.panel3.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.panel3.Location = new System.Drawing.Point(10, 38);
            this.panel3.Name = "panel3";
            this.panel3.Size = new System.Drawing.Size(234, 2);
            this.panel3.TabIndex = 9;
            // 
            // panel4
            // 
            this.panel4.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.panel4.Location = new System.Drawing.Point(10, 37);
            this.panel4.Name = "panel4";
            this.panel4.Size = new System.Drawing.Size(234, 2);
            this.panel4.TabIndex = 10;
            // 
            // alpha
            // 
            this.alpha.ForeColor = System.Drawing.Color.SlateGray;
            this.alpha.Increment = new decimal(new int[] {
            5,
            0,
            0,
            0});
            this.alpha.Location = new System.Drawing.Point(199, 112);
            this.alpha.Maximum = new decimal(new int[] {
            255,
            0,
            0,
            0});
            this.alpha.Name = "alpha";
            this.alpha.Size = new System.Drawing.Size(45, 20);
            this.alpha.TabIndex = 10;
            this.alpha.TextAlign = System.Windows.Forms.HorizontalAlignment.Right;
            this.alpha.UpDownAlign = System.Windows.Forms.LeftRightAlignment.Left;
            this.alpha.Value = new decimal(new int[] {
            127,
            0,
            0,
            0});
            this.alpha.ValueChanged += new System.EventHandler(this.alpha_ValueChanged);
            // 
            // AlephUI
            // 
            this.AutoScaleDimensions = new System.Drawing.SizeF(6F, 13F);
            this.AutoScaleMode = System.Windows.Forms.AutoScaleMode.Font;
            this.BackColor = System.Drawing.SystemColors.ControlDarkDark;
            this.ClientSize = new System.Drawing.Size(284, 441);
            this.Controls.Add(this.panel2);
            this.Controls.Add(this.panel1);
            this.Controls.Add(this.checkBox1);
            this.Icon = ((System.Drawing.Icon)(resources.GetObject("$this.Icon")));
            this.KeyPreview = true;
            this.Name = "AlephUI";
            this.Text = "Aleph";
            this.Load += new System.EventHandler(this.Form1_Load);
            this.KeyPress += new System.Windows.Forms.KeyPressEventHandler(this.AlephUI_KeyPress);
            this.panel1.ResumeLayout(false);
            this.panel1.PerformLayout();
            ((System.ComponentModel.ISupportInitialize)(this.green)).EndInit();
            ((System.ComponentModel.ISupportInitialize)(this.blue)).EndInit();
            ((System.ComponentModel.ISupportInitialize)(this.red)).EndInit();
            this.panel2.ResumeLayout(false);
            this.panel2.PerformLayout();
            ((System.ComponentModel.ISupportInitialize)(this.alpha)).EndInit();
            this.ResumeLayout(false);
            this.PerformLayout();

        }

        #endregion

        private System.Windows.Forms.CheckBox checkBox1;
        private System.ComponentModel.BackgroundWorker localWebServer;
        private System.Windows.Forms.Panel panel1;
        private System.Windows.Forms.Label label2;
        private System.Windows.Forms.Label label1;
        private System.Windows.Forms.CheckBox showNames;
        private System.Windows.Forms.NumericUpDown green;
        private System.Windows.Forms.NumericUpDown blue;
        private System.Windows.Forms.NumericUpDown red;
        private System.Windows.Forms.Panel panel2;
        private System.Windows.Forms.Label label3;
        private System.Windows.Forms.Panel panel3;
        private System.Windows.Forms.Panel panel4;
        private System.Windows.Forms.NumericUpDown alpha;
    }
}

