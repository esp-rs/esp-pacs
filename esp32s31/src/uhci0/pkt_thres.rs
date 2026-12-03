#[doc = "Register `PKT_THRES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PKT_THRES` writer"]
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
    #[doc = "Bits 0:12 - Configures the maximum value of the packet length.\\\\Measurement unit: byte.\\\\Valid only when UHCI_HEAD_EN is 0."]
    #[inline(always)]
    pub fn pkt_thrs(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:12 - Configures the maximum value of the packet length.\\\\Measurement unit: byte.\\\\Valid only when UHCI_HEAD_EN is 0."]
    #[inline(always)]
    pub fn pkt_thrs(&mut self) -> crate::FieldWriter<'_, PKT_THRES_SPEC, 13, u16> {
        <crate::FieldWriter<'_, PKT_THRES_SPEC, 13, u16>>::new(self, 0)
    }
}
#[doc = "`PKT_THRES` register"]
pub struct PKT_THRES_SPEC;
unsafe impl crate::RegisterSpec for PKT_THRES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
