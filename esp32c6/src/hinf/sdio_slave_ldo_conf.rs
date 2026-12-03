#[doc = "Register `SDIO_SLAVE_LDO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDIO_SLAVE_LDO_CONF` writer"]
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
    #[doc = "Bit 0 - control ldo ready signal by sdio slave itself"]
    #[inline(always)]
    pub fn ldo_ready_ctl_in_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - configure ldo ready counting threshold value, the actual counting target is 2^(ldo_ready_thres)-1"]
    #[inline(always)]
    pub fn ldo_ready_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bit 6 - ignore ldo ready signal"]
    #[inline(always)]
    pub fn ldo_ready_ignore_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - control ldo ready signal by sdio slave itself"]
    #[inline(always)]
    pub fn ldo_ready_ctl_in_en(&mut self) -> crate::BitWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:5 - configure ldo ready counting threshold value, the actual counting target is 2^(ldo_ready_thres)-1"]
    #[inline(always)]
    pub fn ldo_ready_thres(&mut self) -> crate::FieldWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC, 5>>::new(self, 1)
    }
    #[doc = "Bit 6 - ignore ldo ready signal"]
    #[inline(always)]
    pub fn ldo_ready_ignore_en(&mut self) -> crate::BitWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_SLAVE_LDO_CONF_SPEC>>::new(self, 6)
    }
}
#[doc = "`SDIO_SLAVE_LDO_CONF` register"]
pub struct SDIO_SLAVE_LDO_CONF_SPEC;
unsafe impl crate::RegisterSpec for SDIO_SLAVE_LDO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x14;
}
