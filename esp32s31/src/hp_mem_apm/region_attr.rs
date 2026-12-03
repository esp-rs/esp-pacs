#[doc = "Register `REGION%s_ATTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION%s_ATTR` writer"]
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
    #[doc = "Bit 0 - Configures the execution authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_x(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the write authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures the read authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures the execution authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures the write authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures the read authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures the execution authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures the write authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures the read authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures the execution authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_x(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures the write authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures the read authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - Set 1 to lock region0 configuration"]
    #[inline(always)]
    pub fn region_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the execution authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_x(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the write authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_w(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures the read authority of REE_MODE 0 in region %s."]
    #[inline(always)]
    pub fn region_r0_r(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Configures the execution authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_x(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures the write authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_w(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures the read authority of REE_MODE 1 in region %s."]
    #[inline(always)]
    pub fn region_r1_r(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - Configures the execution authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_x(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures the write authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_w(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures the read authority of REE_MODE 2 in region %s."]
    #[inline(always)]
    pub fn region_r2_r(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 12 - Configures the execution authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_x(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures the write authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_w(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures the read authority of TEE_MODE in region %s."]
    #[inline(always)]
    pub fn region_tee_r(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - Set 1 to lock region0 configuration"]
    #[inline(always)]
    pub fn region_lock(&mut self) -> crate::BitWriter<'_, REGION_ATTR_SPEC> {
        <crate::BitWriter<'_, REGION_ATTR_SPEC>>::new(self, 16)
    }
}
#[doc = "`REGION%s_ATTR` register"]
pub struct REGION_ATTR_SPEC;
unsafe impl crate::RegisterSpec for REGION_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7000;
}
