#[doc = "Register `HW_STANDBY_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HW_STANDBY_CNT` writer"]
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
    #[doc = "Bits 0:31 - Configure the number of cycles before standby becomes high when TWAI_HW_STANDBY_EN is enabled."]
    #[inline(always)]
    pub fn standby_wait_cnt(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configure the number of cycles before standby becomes high when TWAI_HW_STANDBY_EN is enabled."]
    #[inline(always)]
    pub fn standby_wait_cnt(&mut self) -> crate::FieldWriter<'_, HW_STANDBY_CNT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HW_STANDBY_CNT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HW_STANDBY_CNT` register"]
pub struct HW_STANDBY_CNT_SPEC;
unsafe impl crate::RegisterSpec for HW_STANDBY_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
