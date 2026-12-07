#[doc = "Register `HOST_CM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_CM_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable cm output"]
    #[inline(always)]
    pub fn csi_host_cm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:6 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx_rgb_format(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 7:8 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx_yuv422_format(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_tx(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Configures lane number that csi used, valid only rgb888 to rgb888. 0: 1-lane, 1: 2-lane"]
    #[inline(always)]
    pub fn csi_host_cm_lane_num(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether to swap idi32 high and low 16-bit"]
    #[inline(always)]
    pub fn csi_host_cm_16bit_swap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether to swap idi32 high and low 8-bit"]
    #[inline(always)]
    pub fn csi_host_cm_8bit_swap(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether to enable cm output"]
    #[inline(always)]
    pub fn csi_host_cm_en(&mut self) -> crate::BitWriter<'_, HOST_CM_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_bypass(&mut self) -> crate::BitWriter<'_, HOST_CM_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CM_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx(&mut self) -> crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:6 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx_rgb_format(&mut self) -> crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bits 7:8 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_rx_yuv422_format(&mut self) -> crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 9:10 - Configures whether to bypass cm"]
    #[inline(always)]
    pub fn csi_host_cm_tx(&mut self) -> crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HOST_CM_CTRL_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - Configures lane number that csi used, valid only rgb888 to rgb888. 0: 1-lane, 1: 2-lane"]
    #[inline(always)]
    pub fn csi_host_cm_lane_num(&mut self) -> crate::BitWriter<'_, HOST_CM_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CM_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether to swap idi32 high and low 16-bit"]
    #[inline(always)]
    pub fn csi_host_cm_16bit_swap(&mut self) -> crate::BitWriter<'_, HOST_CM_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CM_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether to swap idi32 high and low 8-bit"]
    #[inline(always)]
    pub fn csi_host_cm_8bit_swap(&mut self) -> crate::BitWriter<'_, HOST_CM_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CM_CTRL_SPEC>>::new(self, 13)
    }
}
#[doc = "`HOST_CM_CTRL` register"]
pub struct HOST_CM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HOST_CM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0803;
}
