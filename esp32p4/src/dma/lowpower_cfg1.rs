#[doc = "Register `LOWPOWER_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOWPOWER_CFG1` writer"]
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
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn glch_lpdly(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn sbiu_lpdly(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn mxif_lpdly(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn glch_lpdly(&mut self) -> crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8> {
        <crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn sbiu_lpdly(&mut self) -> crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8> {
        <crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn mxif_lpdly(&mut self) -> crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8> {
        <crate::FieldWriter<'_, LOWPOWER_CFG1_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`LOWPOWER_CFG1` register"]
pub struct LOWPOWER_CFG1_SPEC;
unsafe impl crate::RegisterSpec for LOWPOWER_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_4040;
}
