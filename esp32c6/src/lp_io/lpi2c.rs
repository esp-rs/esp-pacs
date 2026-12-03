#[doc = "Register `LPI2C` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPI2C` writer"]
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
    #[doc = "Bit 30 - need des"]
    #[inline(always)]
    pub fn lp_i2c_sda_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need des"]
    #[inline(always)]
    pub fn lp_i2c_scl_ie(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - need des"]
    #[inline(always)]
    pub fn lp_i2c_sda_ie(&mut self) -> crate::BitWriter<'_, LPI2C_SPEC> {
        <crate::BitWriter<'_, LPI2C_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need des"]
    #[inline(always)]
    pub fn lp_i2c_scl_ie(&mut self) -> crate::BitWriter<'_, LPI2C_SPEC> {
        <crate::BitWriter<'_, LPI2C_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPI2C` register"]
pub struct LPI2C_SPEC;
unsafe impl crate::RegisterSpec for LPI2C_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
