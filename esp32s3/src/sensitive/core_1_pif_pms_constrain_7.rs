#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_7` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_7` writer"]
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
    #[doc = "Bits 0:1 - Core1 access spi_2 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_spi_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Core1 access spi_3 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_spi_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Core1 access apb_ctrl permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_apb_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Core1 access i2c_ext1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_i2c_ext1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Core1 access sdio_host permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_sdio_host(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Core1 access can permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_can(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Core1 access pwm1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_pwm1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Core1 access i2s1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_i2s1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Core1 access uart2 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_uart2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Core1 access rwbt permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_rwbt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Core1 access wifimac permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_wifimac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Core1 access pwr permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_pwr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Core1 access spi_2 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_spi_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Core1 access spi_3 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_spi_3(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Core1 access apb_ctrl permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_apb_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Core1 access i2c_ext1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_i2c_ext1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Core1 access sdio_host permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_sdio_host(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Core1 access can permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_can(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Core1 access pwm1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_pwm1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Core1 access i2s1 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_i2s1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Core1 access uart2 permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_uart2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 22:23 - Core1 access rwbt permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_rwbt(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 26:27 - Core1 access wifimac permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_wifimac(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - Core1 access pwr permission in world1."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_1_pwr(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_7_SPEC, 2>>::new(self, 28)
    }
}
#[doc = "`CORE_1_PIF_PMS_CONSTRAIN_7` register"]
pub struct CORE_1_PIF_PMS_CONSTRAIN_7_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_PIF_PMS_CONSTRAIN_7_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3cc3_ffff;
}
