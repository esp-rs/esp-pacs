#[doc = "Register `CHIP_INFO_SOURCE_MEM[%s]` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `CHIP_INFO_SOURCE_MEM[%s]` writer"]
#[repr(transparent)]
pub struct W {
    bits: u8,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u8 {
        self.bits
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
}
#[doc = "`CHIP_INFO_SOURCE_MEM[%s]` register"]
pub struct CHIP_INFO_SOURCE_MEM_SPEC;
unsafe impl crate::RegisterSpec for CHIP_INFO_SOURCE_MEM_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
