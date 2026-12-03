#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_3` writer"]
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
    #[doc = "Bits 0:1 - BackUp access spi_2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - BackUp access spi_3 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - BackUp access apb_ctrl permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - BackUp access i2c_ext1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - BackUp access sdio_host permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_sdio_host(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - BackUp access can permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_can(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - BackUp access pwm1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwm1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - BackUp access i2s1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - BackUp access uart2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 22:23 - BackUp access rwbt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rwbt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - BackUp access wifimac permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wifimac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - BackUp access pwr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwr(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - BackUp access spi_2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_2(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - BackUp access spi_3 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_3(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - BackUp access apb_ctrl permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - BackUp access i2c_ext1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - BackUp access sdio_host permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_sdio_host(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - BackUp access can permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_can(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - BackUp access pwm1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwm1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - BackUp access i2s1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - BackUp access uart2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart2(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 22:23 - BackUp access rwbt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rwbt(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 26:27 - BackUp access wifimac permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wifimac(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - BackUp access pwr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwr(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_3_SPEC, 2>>::new(self, 28)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_3` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_3_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3cc3_ffff;
}
