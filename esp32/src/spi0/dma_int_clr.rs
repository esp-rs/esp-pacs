#[doc = "Register `DMA_INT_CLR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_INT_CLR` writer"]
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
    #[doc = "Bit 0 - The clear bit for lack of enough inlink descriptors."]
    #[inline(always)]
    pub fn inlink_dscr_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The clear bit for outlink descriptor error."]
    #[inline(always)]
    pub fn outlink_dscr_error(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The clear bit for inlink descriptor error."]
    #[inline(always)]
    pub fn inlink_dscr_error(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The clear bit for completing usage of a inlink descriptor."]
    #[inline(always)]
    pub fn in_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The clear bit for receiving error."]
    #[inline(always)]
    pub fn in_err_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The clear bit for completing receiving all the packets from host."]
    #[inline(always)]
    pub fn in_suc_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The clear bit for completing usage of a outlink descriptor."]
    #[inline(always)]
    pub fn out_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The clear bit for sending a packet to host done."]
    #[inline(always)]
    pub fn out_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The clear bit for sending all the packets to host done."]
    #[inline(always)]
    pub fn out_total_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The clear bit for lack of enough inlink descriptors."]
    #[inline(always)]
    pub fn inlink_dscr_empty(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The clear bit for outlink descriptor error."]
    #[inline(always)]
    pub fn outlink_dscr_error(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The clear bit for inlink descriptor error."]
    #[inline(always)]
    pub fn inlink_dscr_error(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The clear bit for completing usage of a inlink descriptor."]
    #[inline(always)]
    pub fn in_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The clear bit for receiving error."]
    #[inline(always)]
    pub fn in_err_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The clear bit for completing receiving all the packets from host."]
    #[inline(always)]
    pub fn in_suc_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The clear bit for completing usage of a outlink descriptor."]
    #[inline(always)]
    pub fn out_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The clear bit for sending a packet to host done."]
    #[inline(always)]
    pub fn out_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The clear bit for sending all the packets to host done."]
    #[inline(always)]
    pub fn out_total_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 8)
    }
}
#[doc = "`DMA_INT_CLR` register"]
pub struct DMA_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for DMA_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x01ff;
}
