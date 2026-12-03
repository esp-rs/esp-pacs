#[doc = "Register `VID_MODE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VID_MODE_CFG` writer"]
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
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn vid_mode_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn lp_vsa_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn lp_vbp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn lp_vfp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn lp_vact_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn lp_hbp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn lp_hfp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn frame_bta_ack_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn lp_cmd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn vpg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn vpg_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn vpg_orientation(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn vid_mode_type(&mut self) -> crate::FieldWriter<'_, VID_MODE_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, VID_MODE_CFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn lp_vsa_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn lp_vbp_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn lp_vfp_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn lp_vact_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn lp_hbp_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn lp_hfp_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn frame_bta_ack_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn lp_cmd_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn vpg_en(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn vpg_mode(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn vpg_orientation(&mut self) -> crate::BitWriter<'_, VID_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, VID_MODE_CFG_SPEC>>::new(self, 24)
    }
}
#[doc = "`VID_MODE_CFG` register"]
pub struct VID_MODE_CFG_SPEC;
unsafe impl crate::RegisterSpec for VID_MODE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
