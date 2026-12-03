#[doc = "Register `REGION2_PMS_ATTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION2_PMS_ATTR` writer"]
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
    #[doc = "Bit 0 - Region execute authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_x(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Region write authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Region read authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Region execute authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Region write authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Region read authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Region execute authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Region write authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Region read authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Region execute authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_x(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Region write authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_w(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Region read authority in REE_MODE0"]
    #[inline(always)]
    pub fn region2_r0_pms_r(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Region execute authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_x(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Region write authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_w(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Region read authority in REE_MODE1"]
    #[inline(always)]
    pub fn region2_r1_pms_r(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - Region execute authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_x(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Region write authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_w(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Region read authority in REE_MODE2"]
    #[inline(always)]
    pub fn region2_r2_pms_r(&mut self) -> crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION2_PMS_ATTR_SPEC>>::new(self, 10)
    }
}
#[doc = "`REGION2_PMS_ATTR` register"]
pub struct REGION2_PMS_ATTR_SPEC;
unsafe impl crate::RegisterSpec for REGION2_PMS_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
