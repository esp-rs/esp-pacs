#[doc = "Register `CORE_1_REGION_PMS_CONSTRAIN_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_REGION_PMS_CONSTRAIN_1` writer"]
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
    #[doc = "Bits 0:1 - Region 0 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Region 1 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Region 2 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Region 3 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Region 4 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Region 5 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_5(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Region 6 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_6(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Region 7 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_7(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Region 8 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_8(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Region 9 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_9(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Region 10 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_10(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Region 0 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Region 1 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Region 2 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Region 3 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_3(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Region 4 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_4(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Region 5 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_5(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Region 6 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_6(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Region 7 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_7(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Region 8 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_8(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Region 9 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_9(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Region 10 permission in world 0 for core1."]
    #[inline(always)]
    pub fn core_1_region_pms_constrain_world_0_area_10(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_REGION_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 20)
    }
}
#[doc = "`CORE_1_REGION_PMS_CONSTRAIN_1` register"]
pub struct CORE_1_REGION_PMS_CONSTRAIN_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_REGION_PMS_CONSTRAIN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x003f_ffff;
}
