#[doc = "Register `TIMER_CT_VAL_H` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_CT_VAL_H` writer"]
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
    #[doc = "Bits 0:31 - TWAI FD timer count-to value register, high part. If timestamp valid bit-width less than 33, this field is ignored."]
    #[inline(always)]
    pub fn timer_ct_val_h(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - TWAI FD timer count-to value register, high part. If timestamp valid bit-width less than 33, this field is ignored."]
    #[inline(always)]
    pub fn timer_ct_val_h(&mut self) -> crate::FieldWriter<'_, TIMER_CT_VAL_H_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TIMER_CT_VAL_H_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TIMER_CT_VAL_H` register"]
pub struct TIMER_CT_VAL_H_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CT_VAL_H_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
