#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_5` writer"]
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
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_uart"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uart(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - core_0_pif_pms_constrain_world_1_g0spi_1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_g0spi_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_g0spi_0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_g0spi_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_1_gpio"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_gpio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - core_0_pif_pms_constrain_world_1_fe2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_fe2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_fe"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_fe(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - core_0_pif_pms_constrain_world_1_timer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_1_rtc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rtc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_1_io_mux"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_io_mux(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - core_0_pif_pms_constrain_world_1_wdg"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_wdg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 24:25 - core_0_pif_pms_constrain_world_1_misc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_misc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_i2c"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2c(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_1_uart1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uart1(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - core_0_pif_pms_constrain_world_1_uart"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uart(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - core_0_pif_pms_constrain_world_1_g0spi_1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_g0spi_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - core_0_pif_pms_constrain_world_1_g0spi_0"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_g0spi_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_constrain_world_1_gpio"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_gpio(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - core_0_pif_pms_constrain_world_1_fe2"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_fe2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - core_0_pif_pms_constrain_world_1_fe"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_fe(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - core_0_pif_pms_constrain_world_1_timer"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - core_0_pif_pms_constrain_world_1_rtc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_rtc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - core_0_pif_pms_constrain_world_1_io_mux"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_io_mux(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - core_0_pif_pms_constrain_world_1_wdg"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_wdg(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 24:25 - core_0_pif_pms_constrain_world_1_misc"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_misc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - core_0_pif_pms_constrain_world_1_i2c"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_i2c(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 30:31 - core_0_pif_pms_constrain_world_1_uart1"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_uart1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_5_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CORE_0_PIF_PMS_CONSTRAIN_5` register"]
pub struct CORE_0_PIF_PMS_CONSTRAIN_5_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_PIF_PMS_CONSTRAIN_5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xcf0f_ffff;
}
