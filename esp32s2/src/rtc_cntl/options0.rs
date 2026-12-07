#[doc = "Register `OPTIONS0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OPTIONS0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - {reg_sw_stall_appcpu_c1\\[5:0\\] , reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - When RTC_CNTL_REG_SW_STALL_PROCPU_C1 is configured to 0x21, setting this bit to 0x2 stalls the CPU by SW."]
    #[inline(always)]
    pub fn sw_stall_procpu_c0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 6 - Set this bit to FPD BB_I2C."]
    #[inline(always)]
    pub fn bb_i2c_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to FPU BB_I2C."]
    #[inline(always)]
    pub fn bb_i2c_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to FPD BB_PLL _I2C."]
    #[inline(always)]
    pub fn bbpll_i2c_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to FPU BB_PLL _I2C."]
    #[inline(always)]
    pub fn bbpll_i2c_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to FPD BB_PLL."]
    #[inline(always)]
    pub fn bbpll_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to FPU BB_PLL."]
    #[inline(always)]
    pub fn bbpll_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to FPD the crystal oscillator."]
    #[inline(always)]
    pub fn xtl_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to FPU the crystal oscillator."]
    #[inline(always)]
    pub fn xtl_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn xtl_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pll_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn analog_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn xtl_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pll_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn analog_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to force reset the digital system in deep-sleep."]
    #[inline(always)]
    pub fn dg_wrap_force_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to disable force reset to digital system in deep-sleep."]
    #[inline(always)]
    pub fn dg_wrap_force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - {reg_sw_stall_appcpu_c1\\[5:0\\] , reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c0(&mut self) -> crate::FieldWriter<'_, OPTIONS0_SPEC, 2> {
        <crate::FieldWriter<'_, OPTIONS0_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - When RTC_CNTL_REG_SW_STALL_PROCPU_C1 is configured to 0x21, setting this bit to 0x2 stalls the CPU by SW."]
    #[inline(always)]
    pub fn sw_stall_procpu_c0(&mut self) -> crate::FieldWriter<'_, OPTIONS0_SPEC, 2> {
        <crate::FieldWriter<'_, OPTIONS0_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bit 4 - APP CPU SW reset. (Note, we don’t have APP CPU for ESP32-S2)"]
    #[inline(always)]
    pub fn sw_appcpu_rst(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to reset the CPU by SW."]
    #[inline(always)]
    pub fn sw_procpu_rst(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to FPD BB_I2C."]
    #[inline(always)]
    pub fn bb_i2c_force_pd(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to FPU BB_I2C."]
    #[inline(always)]
    pub fn bb_i2c_force_pu(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to FPD BB_PLL _I2C."]
    #[inline(always)]
    pub fn bbpll_i2c_force_pd(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to FPU BB_PLL _I2C."]
    #[inline(always)]
    pub fn bbpll_i2c_force_pu(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to FPD BB_PLL."]
    #[inline(always)]
    pub fn bbpll_force_pd(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to FPU BB_PLL."]
    #[inline(always)]
    pub fn bbpll_force_pu(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to FPD the crystal oscillator."]
    #[inline(always)]
    pub fn xtl_force_pd(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to FPU the crystal oscillator."]
    #[inline(always)]
    pub fn xtl_force_pu(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn xtl_force_iso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pll_force_iso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn analog_force_iso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn xtl_force_noiso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pll_force_noiso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn analog_force_noiso(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to force reset the digital system in deep-sleep."]
    #[inline(always)]
    pub fn dg_wrap_force_rst(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to disable force reset to digital system in deep-sleep."]
    #[inline(always)]
    pub fn dg_wrap_force_norst(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to reset the system via SW."]
    #[inline(always)]
    pub fn sw_sys_rst(&mut self) -> crate::BitWriter<'_, OPTIONS0_SPEC> {
        <crate::BitWriter<'_, OPTIONS0_SPEC>>::new(self, 31)
    }
}
#[doc = "`OPTIONS0` register"]
pub struct OPTIONS0_SPEC;
unsafe impl crate::RegisterSpec for OPTIONS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1c00_2000;
}
