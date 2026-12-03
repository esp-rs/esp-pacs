#[doc = "Register `EXT_XTL_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_XTL_CONF` writer"]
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
    #[doc = "Bit 0 - xtal 32k watch dog enable"]
    #[inline(always)]
    pub fn xtal32k_wdt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - xtal 32k watch dog clock force on"]
    #[inline(always)]
    pub fn xtal32k_wdt_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - xtal 32k watch dog sw reset"]
    #[inline(always)]
    pub fn xtal32k_wdt_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - xtal 32k external xtal clock force on"]
    #[inline(always)]
    pub fn xtal32k_ext_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - xtal 32k switch to back up clock when xtal is dead"]
    #[inline(always)]
    pub fn xtal32k_auto_backup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - xtal 32k restart xtal when xtal is dead"]
    #[inline(always)]
    pub fn xtal32k_auto_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - xtal 32k switch back xtal when xtal is restarted"]
    #[inline(always)]
    pub fn xtal32k_auto_return(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Xtal 32k xpd control by sw or fsm"]
    #[inline(always)]
    pub fn xtal32k_xpd_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - apply an internal clock to help xtal 32k to start"]
    #[inline(always)]
    pub fn enckinit_xtal_32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 0: single-end buffer 1: differential buffer"]
    #[inline(always)]
    pub fn dbuf_xtal_32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:12 - xtal_32k gm control"]
    #[inline(always)]
    pub fn dgm_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bits 13:15 - DRES_XTAL_32K"]
    #[inline(always)]
    pub fn dres_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bit 16 - XPD_XTAL_32K"]
    #[inline(always)]
    pub fn xpd_xtal_32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:19 - DAC_XTAL_32K"]
    #[inline(always)]
    pub fn dac_xtal_32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - state of 32k_wdt"]
    #[inline(always)]
    pub fn wdt_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23 - XTAL_32K sel. 0: external XTAL_32K, 1: CLK from RTC pad X32P_C"]
    #[inline(always)]
    pub fn xtal32k_gpio_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: power down XTAL at high level, 1: power down XTAL at low level"]
    #[inline(always)]
    pub fn xtl_ext_ctr_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved register"]
    #[inline(always)]
    pub fn xtl_ext_ctr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - xtal 32k watch dog enable"]
    #[inline(always)]
    pub fn xtal32k_wdt_en(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - xtal 32k watch dog clock force on"]
    #[inline(always)]
    pub fn xtal32k_wdt_clk_fo(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - xtal 32k watch dog sw reset"]
    #[inline(always)]
    pub fn xtal32k_wdt_reset(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - xtal 32k external xtal clock force on"]
    #[inline(always)]
    pub fn xtal32k_ext_clk_fo(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - xtal 32k switch to back up clock when xtal is dead"]
    #[inline(always)]
    pub fn xtal32k_auto_backup(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - xtal 32k restart xtal when xtal is dead"]
    #[inline(always)]
    pub fn xtal32k_auto_restart(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - xtal 32k switch back xtal when xtal is restarted"]
    #[inline(always)]
    pub fn xtal32k_auto_return(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Xtal 32k xpd control by sw or fsm"]
    #[inline(always)]
    pub fn xtal32k_xpd_force(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - apply an internal clock to help xtal 32k to start"]
    #[inline(always)]
    pub fn enckinit_xtal_32k(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 0: single-end buffer 1: differential buffer"]
    #[inline(always)]
    pub fn dbuf_xtal_32k(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:12 - xtal_32k gm control"]
    #[inline(always)]
    pub fn dgm_xtal_32k(&mut self) -> crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3>>::new(self, 10)
    }
    #[doc = "Bits 13:15 - DRES_XTAL_32K"]
    #[inline(always)]
    pub fn dres_xtal_32k(&mut self) -> crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3>>::new(self, 13)
    }
    #[doc = "Bit 16 - XPD_XTAL_32K"]
    #[inline(always)]
    pub fn xpd_xtal_32k(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:19 - DAC_XTAL_32K"]
    #[inline(always)]
    pub fn dac_xtal_32k(&mut self) -> crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_XTL_CONF_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bit 23 - XTAL_32K sel. 0: external XTAL_32K, 1: CLK from RTC pad X32P_C"]
    #[inline(always)]
    pub fn xtal32k_gpio_sel(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 30 - 0: power down XTAL at high level, 1: power down XTAL at low level"]
    #[inline(always)]
    pub fn xtl_ext_ctr_lv(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved register"]
    #[inline(always)]
    pub fn xtl_ext_ctr_en(&mut self) -> crate::BitWriter<'_, EXT_XTL_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_XTL_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`EXT_XTL_CONF` register"]
pub struct EXT_XTL_CONF_SPEC;
unsafe impl crate::RegisterSpec for EXT_XTL_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0006_6c80;
}
