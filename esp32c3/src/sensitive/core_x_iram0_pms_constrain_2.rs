#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_2` writer"]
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
    #[doc = "Bits 0:2 - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14 - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &self,
    ) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 18:20 - core_x_iram0_pms_constrain_rom_world_0_pms"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_rom_world_0_pms(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - core_x_iram0_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - core_x_iram0_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - core_x_iram0_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11 - core_x_iram0_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_pms_3(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:14 - core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 18:20 - core_x_iram0_pms_constrain_rom_world_0_pms"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_rom_world_0_pms(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC, 3>>::new(self, 18)
    }
}
#[doc = "`CORE_X_IRAM0_PMS_CONSTRAIN_2` register"]
pub struct CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC;
unsafe impl crate::RegisterSpec for CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001c_7fff;
}
