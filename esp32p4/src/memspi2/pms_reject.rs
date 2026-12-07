#[doc = "Register `PMS_REJECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PMS_REJECT` writer"]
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
    #[doc = "Bits 0:26"]
    #[inline(always)]
    pub fn reject_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn pms_ld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pms_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn pms_multi_hit(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn pms_ivd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:26"]
    #[inline(always)]
    pub fn reject_addr(&mut self) -> crate::FieldWriter<'_, PMS_REJECT_SPEC, 27, u32> {
        <crate::FieldWriter<'_, PMS_REJECT_SPEC, 27, u32>>::new(self, 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pm_en(&mut self) -> crate::BitWriter<'_, PMS_REJECT_SPEC> {
        <crate::BitWriter<'_, PMS_REJECT_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn pms_ld(&mut self) -> crate::BitWriter<'_, PMS_REJECT_SPEC> {
        <crate::BitWriter<'_, PMS_REJECT_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pms_st(&mut self) -> crate::BitWriter<'_, PMS_REJECT_SPEC> {
        <crate::BitWriter<'_, PMS_REJECT_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn pms_multi_hit(&mut self) -> crate::BitWriter<'_, PMS_REJECT_SPEC> {
        <crate::BitWriter<'_, PMS_REJECT_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn pms_ivd(&mut self) -> crate::BitWriter<'_, PMS_REJECT_SPEC> {
        <crate::BitWriter<'_, PMS_REJECT_SPEC>>::new(self, 31)
    }
}
#[doc = "`PMS_REJECT` register"]
pub struct PMS_REJECT_SPEC;
unsafe impl crate::RegisterSpec for PMS_REJECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
