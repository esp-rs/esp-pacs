#[doc = "Register `CSI_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CSI_EN` writer"]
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
    #[doc = "Bit 0 - 0: disable csi bridge. 1: enable csi bridge."]
    #[inline(always)]
    pub fn csi_brig_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 0: release csi bridge reset. 1: enable csi bridge reset."]
    #[inline(always)]
    pub fn csi_brig_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 0: disable csi bridge. 1: enable csi bridge."]
    #[inline(always)]
    pub fn csi_brig_en(&mut self) -> crate::BitWriter<'_, CSI_EN_SPEC> {
        <crate::BitWriter<'_, CSI_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 0: release csi bridge reset. 1: enable csi bridge reset."]
    #[inline(always)]
    pub fn csi_brig_rst(&mut self) -> crate::BitWriter<'_, CSI_EN_SPEC> {
        <crate::BitWriter<'_, CSI_EN_SPEC>>::new(self, 1)
    }
}
#[doc = "`CSI_EN` register"]
pub struct CSI_EN_SPEC;
unsafe impl crate::RegisterSpec for CSI_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
