#[doc = "Register `SCL_STRETCH_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_STRETCH_CONF` writer"]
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
    #[doc = "Bits 0:9 - reg_stretch_protect_num"]
    #[inline(always)]
    pub fn stretch_protect_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - reg_slave_scl_stretch_en"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_slave_byte_ack_ctl_en"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_slave_byte_ack_lvl"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - reg_stretch_protect_num"]
    #[inline(always)]
    pub fn stretch_protect_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_STRETCH_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SCL_STRETCH_CONF_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bit 10 - reg_slave_scl_stretch_en"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - reg_slave_scl_stretch_clr"]
    #[inline(always)]
    pub fn slave_scl_stretch_clr(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - reg_slave_byte_ack_ctl_en"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - reg_slave_byte_ack_lvl"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 13)
    }
}
#[doc = "`SCL_STRETCH_CONF` register"]
pub struct SCL_STRETCH_CONF_SPEC;
unsafe impl crate::RegisterSpec for SCL_STRETCH_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
