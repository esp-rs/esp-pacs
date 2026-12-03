#[doc = "Register `MODSLP_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODSLP_STATUS` writer"]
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
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modslp_run_time_wake(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modslp_rfoff_wake(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn modslp_intr_wake(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn modslp_run_time_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modslp_run_time_wake(&mut self) -> crate::BitWriter<'_, MODSLP_STATUS_SPEC> {
        <crate::BitWriter<'_, MODSLP_STATUS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modslp_rfoff_wake(&mut self) -> crate::BitWriter<'_, MODSLP_STATUS_SPEC> {
        <crate::BitWriter<'_, MODSLP_STATUS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn modslp_intr_wake(&mut self) -> crate::BitWriter<'_, MODSLP_STATUS_SPEC> {
        <crate::BitWriter<'_, MODSLP_STATUS_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn modslp_run_time_cnt(&mut self) -> crate::FieldWriter<'_, MODSLP_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, MODSLP_STATUS_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`MODSLP_STATUS` register"]
pub struct MODSLP_STATUS_SPEC;
unsafe impl crate::RegisterSpec for MODSLP_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
