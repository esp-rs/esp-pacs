#[doc = "Register `FILTER_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CNT` writer"]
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
    #[doc = "Bits 0:31 - protect time after det the frist zero det int,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn filter_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - protect time after det the frist zero det int,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn filter_cnt(&mut self) -> crate::FieldWriter<'_, FILTER_CNT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, FILTER_CNT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`FILTER_CNT` register"]
pub struct FILTER_CNT_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
