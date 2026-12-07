#[doc = "Register `LPPERI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPPERI` writer"]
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
    #[doc = "Bits 12:23 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_32k_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_slow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_fast(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&self) -> crate::BitReader {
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
    #[doc = "Bits 12:23 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_div_num(&mut self) -> crate::FieldWriter<'_, LPPERI_SPEC, 12, u16> {
        <crate::FieldWriter<'_, LPPERI_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_bletimer_32k_sel(&mut self) -> crate::FieldWriter<'_, LPPERI_SPEC, 2> {
        <crate::FieldWriter<'_, LPPERI_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_slow(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_sel_osc_fast(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_sel_xtal32k(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&mut self) -> crate::BitWriter<'_, LPPERI_SPEC> {
        <crate::BitWriter<'_, LPPERI_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPPERI` register"]
pub struct LPPERI_SPEC;
unsafe impl crate::RegisterSpec for LPPERI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_0000;
}
