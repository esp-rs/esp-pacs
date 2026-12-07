#[doc = "Register `SFD_TIMEOUT_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SFD_TIMEOUT_CNT` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sfd_timeout_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn rx_filter_not_work_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sfd_timeout_cnt(&mut self) -> crate::FieldWriter<'_, SFD_TIMEOUT_CNT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SFD_TIMEOUT_CNT_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn rx_filter_not_work_cnt(
        &mut self,
    ) -> crate::FieldWriter<'_, SFD_TIMEOUT_CNT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SFD_TIMEOUT_CNT_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SFD_TIMEOUT_CNT` register"]
pub struct SFD_TIMEOUT_CNT_SPEC;
unsafe impl crate::RegisterSpec for SFD_TIMEOUT_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
