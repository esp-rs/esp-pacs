#[doc = "Register `CORE_X_DRAM0_PMS_CONSTRAIN_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_X_DRAM0_PMS_CONSTRAIN_1` writer"]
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
    #[doc = "Bits 0:1 - core0/core1's permission of data region0 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - core0/core1's permission of data region1 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - core0/core1's permission of data region2 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - core0/core1's permission of data region3 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - core0/core1's permission of dcache data sram block0 in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &self,
    ) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core0/core1's permission of dcache data sram block1 in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_cachedataarray_pms_1(
        &self,
    ) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - core0/core1's permission of data region0 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - core0/core1's permission of data region1 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - core0/core1's permission of data region2 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - core0/core1's permission of data region3 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - core0/core1's permission of dcache data sram block0 in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_cachedataarray_pms_0(
        &self,
    ) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - core0/core1's permission of dcache data sram block1 in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_cachedataarray_pms_1(
        &self,
    ) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - core0/core1's permission(sotre,load) of rom in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_rom_world_0_pms(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core0/core1's permission(sotre,load) of rom in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_rom_world_1_pms(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - core0/core1's permission of data region0 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - core0/core1's permission of data region1 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - core0/core1's permission of data region2 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - core0/core1's permission of data region3 of SRAM in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_pms_3(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - core0/core1's permission of dcache data sram block0 in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_cachedataarray_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - core0/core1's permission of dcache data sram block1 in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_0_cachedataarray_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - core0/core1's permission of data region0 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - core0/core1's permission of data region1 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - core0/core1's permission of data region2 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - core0/core1's permission of data region3 of SRAM in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_pms_3(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - core0/core1's permission of dcache data sram block0 in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_cachedataarray_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - core0/core1's permission of dcache data sram block1 in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_sram_world_1_cachedataarray_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - core0/core1's permission(sotre,load) of rom in world0."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_rom_world_0_pms(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - core0/core1's permission(sotre,load) of rom in world1."]
    #[inline(always)]
    pub fn core_x_dram0_pms_constrain_rom_world_1_pms(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 26)
    }
}
#[doc = "`CORE_X_DRAM0_PMS_CONSTRAIN_1` register"]
pub struct CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0fff_ffff;
}
