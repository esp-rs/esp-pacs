#[doc = "Register `HOST_SLCHOST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SLCHOST_CONF` writer"]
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
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn host_frc_sdio11(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9"]
    #[inline(always)]
    pub fn host_frc_sdio20(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14"]
    #[inline(always)]
    pub fn host_frc_neg_samp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 15:19"]
    #[inline(always)]
    pub fn host_frc_pos_samp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x1f) as u8)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn host_frc_quick_in(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn host_sdio20_int_delay(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn host_sdio_pad_pullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn host_hspeed_con_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn host_frc_sdio11(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9"]
    #[inline(always)]
    pub fn host_frc_sdio20(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 10:14"]
    #[inline(always)]
    pub fn host_frc_neg_samp(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5>>::new(self, 10)
    }
    #[doc = "Bits 15:19"]
    #[inline(always)]
    pub fn host_frc_pos_samp(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5>>::new(self, 15)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn host_frc_quick_in(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_SPEC, 5>>::new(self, 20)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn host_sdio20_int_delay(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn host_sdio_pad_pullup(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn host_hspeed_con_en(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_CONF_SPEC>>::new(self, 27)
    }
}
#[doc = "`HOST_SLCHOST_CONF` register"]
pub struct HOST_SLCHOST_CONF_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
