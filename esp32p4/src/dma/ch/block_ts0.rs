#[doc = "Register `BLOCK_TS0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLOCK_TS0` writer"]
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
    #[doc = "Bits 0:21 - NA"]
    #[inline(always)]
    pub fn ch1_block_ts(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - NA"]
    #[inline(always)]
    pub fn ch1_block_ts(&mut self) -> crate::FieldWriter<'_, BLOCK_TS0_SPEC, 22, u32> {
        <crate::FieldWriter<'_, BLOCK_TS0_SPEC, 22, u32>>::new(self, 0)
    }
}
#[doc = "`BLOCK_TS0` register"]
pub struct BLOCK_TS0_SPEC;
unsafe impl crate::RegisterSpec for BLOCK_TS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
