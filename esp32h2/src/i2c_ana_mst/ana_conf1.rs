#[doc = "Register `ANA_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_CONF1` writer"]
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
    #[doc = "Bit 6 - Clear to select"]
    #[inline(always)]
    pub fn bias_rd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Clear to select"]
    #[inline(always)]
    pub fn bbpll_rd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Clear to select"]
    #[inline(always)]
    pub fn ulp_cal_rd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Clear to select"]
    #[inline(always)]
    pub fn sar_i2c_rd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Clear to select"]
    #[inline(always)]
    pub fn dig_reg_rd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 24:31 - ?"]
    #[inline(always)]
    pub fn status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 6 - Clear to select"]
    #[inline(always)]
    pub fn bias_rd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Clear to select"]
    #[inline(always)]
    pub fn bbpll_rd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Clear to select"]
    #[inline(always)]
    pub fn ulp_cal_rd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Clear to select"]
    #[inline(always)]
    pub fn sar_i2c_rd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Clear to select"]
    #[inline(always)]
    pub fn dig_reg_rd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF1_SPEC> {
        <crate::BitWriter<'_, ANA_CONF1_SPEC>>::new(self, 18)
    }
}
#[doc = "`ANA_CONF1` register"]
pub struct ANA_CONF1_SPEC;
unsafe impl crate::RegisterSpec for ANA_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
