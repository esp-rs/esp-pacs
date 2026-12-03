#[doc = "Register `ANA_PERI_PWR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_PERI_PWR_CTRL` writer"]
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
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn xpd_perif_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn rstb_perif_i2c(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn xpd_perif_i2c(&mut self) -> crate::BitWriter<'_, ANA_PERI_PWR_CTRL_SPEC> {
        <crate::BitWriter<'_, ANA_PERI_PWR_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn rstb_perif_i2c(&mut self) -> crate::BitWriter<'_, ANA_PERI_PWR_CTRL_SPEC> {
        <crate::BitWriter<'_, ANA_PERI_PWR_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`ANA_PERI_PWR_CTRL` register"]
pub struct ANA_PERI_PWR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ANA_PERI_PWR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
