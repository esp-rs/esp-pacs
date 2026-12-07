#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_1` writer"]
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
    #[doc = "Bits 0:1 - BackUp access uart permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - BackUp access g0spi_1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - BackUp access g0spi_0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - BackUp access gpio permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_gpio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - BackUp access fe2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - BackUp access fe permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - BackUp access rtc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - BackUp access io_mux permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_io_mux(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:21 - BackUp access hinf permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_hinf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:25 - BackUp access misc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_misc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - BackUp access i2c permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - BackUp access i2s0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - BackUp access uart1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart1(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - BackUp access uart permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - BackUp access g0spi_1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - BackUp access g0spi_0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_0(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - BackUp access gpio permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_gpio(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - BackUp access fe2 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe2(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - BackUp access fe permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 14:15 - BackUp access rtc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - BackUp access io_mux permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_io_mux(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 20:21 - BackUp access hinf permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_hinf(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 24:25 - BackUp access misc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_misc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - BackUp access i2c permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - BackUp access i2s0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s0(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - BackUp access uart1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_1` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_1_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff33_cfff;
}
