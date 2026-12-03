#[doc = "Register `SDIO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDIO_CONF` writer"]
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
    #[doc = "Bits 0:7 - timer count to apply reg_sdio_dcap after sdio power on"]
    #[inline(always)]
    pub fn sdio_timer_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 9:10 - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current set to 3 after several us."]
    #[inline(always)]
    pub fn sdio_dthdrv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:12 - ability to prevent LDO from overshoot"]
    #[inline(always)]
    pub fn sdio_dcap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - add resistor from ldo output to ground. 0: no res 1: 6k 2: 4k 3: 2k"]
    #[inline(always)]
    pub fn sdio_initi(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - 0 to set init\\[1:0\\]=0"]
    #[inline(always)]
    pub fn sdio_en_initi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
    #[inline(always)]
    pub fn sdio_dcurlim(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - select current limit mode"]
    #[inline(always)]
    pub fn sdio_modecurlim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - enable current limit"]
    #[inline(always)]
    pub fn sdio_encurlim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
    #[inline(always)]
    pub fn sdio_reg_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - 1: use SW option to control SDIO_REG 0: use state machine"]
    #[inline(always)]
    pub fn sdio_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn sdio_tieh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - read only register for REG1P8_READY"]
    #[inline(always)]
    pub fn reg1p8_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefl_sdio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefm_sdio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefh_sdio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - SW option for XPD_VOOSDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn xpd_sdio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - timer count to apply reg_sdio_dcap after sdio power on"]
    #[inline(always)]
    pub fn sdio_timer_target(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 9:10 - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current set to 3 after several us."]
    #[inline(always)]
    pub fn sdio_dthdrv(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bits 11:12 - ability to prevent LDO from overshoot"]
    #[inline(always)]
    pub fn sdio_dcap(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:14 - add resistor from ldo output to ground. 0: no res 1: 6k 2: 4k 3: 2k"]
    #[inline(always)]
    pub fn sdio_initi(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bit 15 - 0 to set init\\[1:0\\]=0"]
    #[inline(always)]
    pub fn sdio_en_initi(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:18 - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
    #[inline(always)]
    pub fn sdio_dcurlim(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 19 - select current limit mode"]
    #[inline(always)]
    pub fn sdio_modecurlim(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - enable current limit"]
    #[inline(always)]
    pub fn sdio_encurlim(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
    #[inline(always)]
    pub fn sdio_reg_pd_en(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - 1: use SW option to control SDIO_REG 0: use state machine"]
    #[inline(always)]
    pub fn sdio_force(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn sdio_tieh(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefl_sdio(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefm_sdio(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bits 29:30 - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefh_sdio(&mut self) -> crate::FieldWriter<'_, SDIO_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SDIO_CONF_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - SW option for XPD_VOOSDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn xpd_sdio(&mut self) -> crate::BitWriter<'_, SDIO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SDIO_CONF` register"]
pub struct SDIO_CONF_SPEC;
unsafe impl crate::RegisterSpec for SDIO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02b0_be0a;
}
