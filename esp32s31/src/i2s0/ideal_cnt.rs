#[doc = "Register `IDEAL_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IDEAL_CNT` writer"]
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
    #[doc = "Bits 0:30 - tx fifo counter ideal value."]
    #[inline(always)]
    pub fn tx_ideal_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:30 - tx fifo counter ideal value."]
    #[inline(always)]
    pub fn tx_ideal_cnt(&mut self) -> crate::FieldWriter<'_, IDEAL_CNT_SPEC, 31, u32> {
        <crate::FieldWriter<'_, IDEAL_CNT_SPEC, 31, u32>>::new(self, 0)
    }
}
#[doc = "`IDEAL_CNT` register"]
pub struct IDEAL_CNT_SPEC;
unsafe impl crate::RegisterSpec for IDEAL_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
