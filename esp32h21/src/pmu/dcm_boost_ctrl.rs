#[doc = "Register `DCM_BOOST_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCM_BOOST_CTRL` writer"]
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
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_ccm_ctrlen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_ccm_enb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_dreg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_ccm_ctrlen(&mut self) -> crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_ccm_enb(&mut self) -> crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_en(&mut self) -> crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_BOOST_CTRL_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn dcdc_boost_dreg(&mut self) -> crate::FieldWriter<'_, DCM_BOOST_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, DCM_BOOST_CTRL_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`DCM_BOOST_CTRL` register"]
pub struct DCM_BOOST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DCM_BOOST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3b80_0000;
}
