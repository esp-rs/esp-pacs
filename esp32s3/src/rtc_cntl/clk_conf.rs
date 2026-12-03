#[doc = "Register `CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF` writer"]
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
    #[doc = "Bit 1 - force efuse clk gating"]
    #[inline(always)]
    pub fn efuse_clk_force_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - force efuse clk nogating"]
    #[inline(always)]
    pub fn efuse_clk_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - used to sync reg_ck8m_div_sel bus. Clear vld before set reg_ck8m_div_sel, then set vld to actually switch the clk"]
    #[inline(always)]
    pub fn ck8m_div_sel_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - CK8M_D256_OUT divider. 00: div128, 01: div256, 10: div512, 11: div1024."]
    #[inline(always)]
    pub fn ck8m_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - disable CK8M and CK8M_D256_OUT"]
    #[inline(always)]
    pub fn enb_ck8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1: CK8M_D256_OUT is actually CK8M, 0: CK8M_D256_OUT is CK8M divided by 256"]
    #[inline(always)]
    pub fn enb_ck8m_div(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - enable CK_XTAL_32K for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_xtal32k_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - enable CK8M_D256_OUT for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_d256_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - enable CK8M for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 12:14 - divider = reg_ck8m_div_sel + 1"]
    #[inline(always)]
    pub fn ck8m_div_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - XTAL force no gating during sleep"]
    #[inline(always)]
    pub fn xtal_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - CK8M force no gating during sleep"]
    #[inline(always)]
    pub fn ck8m_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:24 - CK8M_DFREQ"]
    #[inline(always)]
    pub fn ck8m_dfreq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0xff) as u8)
    }
    #[doc = "Bit 25 - CK8M force power down"]
    #[inline(always)]
    pub fn ck8m_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - CK8M force power up"]
    #[inline(always)]
    pub fn ck8m_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - force global xtal gating"]
    #[inline(always)]
    pub fn xtal_global_force_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - force global xtal no gating"]
    #[inline(always)]
    pub fn xtal_global_force_nogating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - fast_clk_rtc sel. 0: XTAL div 4, 1: CK8M"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - select slow clock"]
    #[inline(always)]
    pub fn ana_clk_rtc_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - force efuse clk gating"]
    #[inline(always)]
    pub fn efuse_clk_force_gating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - force efuse clk nogating"]
    #[inline(always)]
    pub fn efuse_clk_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - used to sync reg_ck8m_div_sel bus. Clear vld before set reg_ck8m_div_sel, then set vld to actually switch the clk"]
    #[inline(always)]
    pub fn ck8m_div_sel_vld(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - CK8M_D256_OUT divider. 00: div128, 01: div256, 10: div512, 11: div1024."]
    #[inline(always)]
    pub fn ck8m_div(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - disable CK8M and CK8M_D256_OUT"]
    #[inline(always)]
    pub fn enb_ck8m(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1: CK8M_D256_OUT is actually CK8M, 0: CK8M_D256_OUT is CK8M divided by 256"]
    #[inline(always)]
    pub fn enb_ck8m_div(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - enable CK_XTAL_32K for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_xtal32k_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - enable CK8M_D256_OUT for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_d256_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - enable CK8M for digital core (no relationship with RTC core)"]
    #[inline(always)]
    pub fn dig_clk8m_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 12:14 - divider = reg_ck8m_div_sel + 1"]
    #[inline(always)]
    pub fn ck8m_div_sel(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15 - XTAL force no gating during sleep"]
    #[inline(always)]
    pub fn xtal_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - CK8M force no gating during sleep"]
    #[inline(always)]
    pub fn ck8m_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:24 - CK8M_DFREQ"]
    #[inline(always)]
    pub fn ck8m_dfreq(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 8>>::new(self, 17)
    }
    #[doc = "Bit 25 - CK8M force power down"]
    #[inline(always)]
    pub fn ck8m_force_pd(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - CK8M force power up"]
    #[inline(always)]
    pub fn ck8m_force_pu(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - force global xtal gating"]
    #[inline(always)]
    pub fn xtal_global_force_gating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - force global xtal no gating"]
    #[inline(always)]
    pub fn xtal_global_force_nogating(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - fast_clk_rtc sel. 0: XTAL div 4, 1: CK8M"]
    #[inline(always)]
    pub fn fast_clk_rtc_sel(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - select slow clock"]
    #[inline(always)]
    pub fn ana_clk_rtc_sel(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CLK_CONF` register"]
pub struct CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1158_321c;
}
