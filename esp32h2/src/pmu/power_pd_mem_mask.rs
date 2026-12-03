#[doc = "Register `POWER_PD_MEM_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_PD_MEM_MASK` writer"]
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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem2_pd_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem1_pd_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem0_pd_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 17:21 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem2_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem1_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem0_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem2_pd_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem1_pd_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 10:14 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem0_pd_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 10)
    }
    #[doc = "Bits 17:21 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem2_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:26 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem1_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 22)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_hp_mem0_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MEM_MASK_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`POWER_PD_MEM_MASK` register"]
pub struct POWER_PD_MEM_MASK_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_MEM_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
