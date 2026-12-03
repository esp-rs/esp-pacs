#[doc = "Register `TX_CCM_SCHEDULE_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CCM_SCHEDULE_STATUS` writer"]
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
    #[doc = "Bits 0:30"]
    #[inline(always)]
    pub fn tx_ccm_schedule_status(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:30"]
    #[inline(always)]
    pub fn tx_ccm_schedule_status(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_CCM_SCHEDULE_STATUS_SPEC, 31, u32> {
        <crate::FieldWriter<'_, TX_CCM_SCHEDULE_STATUS_SPEC, 31, u32>>::new(self, 0)
    }
}
#[doc = "`TX_CCM_SCHEDULE_STATUS` register"]
pub struct TX_CCM_SCHEDULE_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TX_CCM_SCHEDULE_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
