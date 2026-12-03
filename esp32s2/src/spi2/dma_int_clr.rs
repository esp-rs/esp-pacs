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
    #[doc = "Bit 0 - The clear bit for lack of enough inlink descriptors. Can be configured in CONF state."]
    #[inline(always)]
    pub fn inlink_dscr_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The clear bit for outlink descriptor error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn outlink_dscr_error(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The clear bit for inlink descriptor error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn inlink_dscr_error(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The clear bit for completing usage of a inlink descriptor. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The clear bit for receiving error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_err_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The clear bit for completing receiving all the packets from host. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_suc_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The clear bit for completing usage of a outlink descriptor. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The clear bit for sending a packet to host done. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The clear bit for sending all the packets to host done. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_total_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: Clear SPI_INFIFO_FULL_ERR_INT_RAW. 0: not valid. Can be changed by CONF_buf."]
    #[inline(always)]
    pub fn infifo_full_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 1: Clear SPI_OUTFIFO_EMPTY_ERR_INT_RAW signal. 0: not valid. Can be changed by CONF_buf."]
    #[inline(always)]
    pub fn outfifo_empty_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The clear bit for SPI slave CMD6 interrupt."]
    #[inline(always)]
    pub fn slv_cmd6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The clear bit for SPI slave CMD7 interrupt."]
    #[inline(always)]
    pub fn slv_cmd7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The clear bit for SPI slave CMD8 interrupt."]
    #[inline(always)]
    pub fn slv_cmd8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - The clear bit for SPI slave CMD9 interrupt."]
    #[inline(always)]
    pub fn slv_cmd9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The clear bit for SPI slave CMDA interrupt."]
    #[inline(always)]
    pub fn slv_cmda(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The clear bit for lack of enough inlink descriptors. Can be configured in CONF state."]
    #[inline(always)]
    pub fn inlink_dscr_empty(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The clear bit for outlink descriptor error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn outlink_dscr_error(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The clear bit for inlink descriptor error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn inlink_dscr_error(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The clear bit for completing usage of a inlink descriptor. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The clear bit for receiving error. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_err_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The clear bit for completing receiving all the packets from host. Can be configured in CONF state."]
    #[inline(always)]
    pub fn in_suc_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The clear bit for completing usage of a outlink descriptor. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The clear bit for sending a packet to host done. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The clear bit for sending all the packets to host done. Can be configured in CONF state."]
    #[inline(always)]
    pub fn out_total_eof(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: Clear SPI_INFIFO_FULL_ERR_INT_RAW. 0: not valid. Can be changed by CONF_buf."]
    #[inline(always)]
    pub fn infifo_full_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - 1: Clear SPI_OUTFIFO_EMPTY_ERR_INT_RAW signal. 0: not valid. Can be changed by CONF_buf."]
    #[inline(always)]
    pub fn outfifo_empty_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The clear bit for SPI slave CMD6 interrupt."]
    #[inline(always)]
    pub fn slv_cmd6(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The clear bit for SPI slave CMD7 interrupt."]
    #[inline(always)]
    pub fn slv_cmd7(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The clear bit for SPI slave CMD8 interrupt."]
    #[inline(always)]
    pub fn slv_cmd8(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - The clear bit for SPI slave CMD9 interrupt."]
    #[inline(always)]
    pub fn slv_cmd9(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The clear bit for SPI slave CMDA interrupt."]
    #[inline(always)]
    pub fn slv_cmda(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 15)
    }
}
#[doc = "`DMA_INT_CLR` register"]
pub struct DMA_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for DMA_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xffff;
}
