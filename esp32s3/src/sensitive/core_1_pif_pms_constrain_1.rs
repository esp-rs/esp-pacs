#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_1` writer"]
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
    #[doc = "Bits 0:1 - Core1 access uart permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uart(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Core1 access g0spi_1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_g0spi_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Core1 access g0spi_0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_g0spi_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Core1 access gpio permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_gpio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Core1 access fe2 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_fe2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Core1 access fe permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_fe(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Core1 access rtc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_rtc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Core1 access io_mux permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_io_mux(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Core1 access hinf permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_hinf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Core1 access misc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_misc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Core1 access i2c permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2c(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Core1 access i2s0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2s0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Core1 access uart1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uart1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Core1 access uart permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uart(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Core1 access g0spi_1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_g0spi_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Core1 access g0spi_0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_g0spi_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Core1 access gpio permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_gpio(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Core1 access fe2 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_fe2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Core1 access fe permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_fe(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 14:15 - Core1 access rtc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_rtc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Core1 access io_mux permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_io_mux(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 20:21 - Core1 access hinf permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_hinf(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 24:25 - Core1 access misc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_misc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - Core1 access i2c permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2c(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - Core1 access i2s0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2s0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - Core1 access uart1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uart1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CORE_1_PIF_PMS_CONSTRAIN_1` register"]
pub struct CORE_1_PIF_PMS_CONSTRAIN_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_PIF_PMS_CONSTRAIN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff33_cfff;
}
