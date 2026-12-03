#[doc = "Register `CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG` writer"]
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
    #[doc = "Bit 2 - 0:8bit qnr,1:12bit qnr(TBD)"]
    #[inline(always)]
    pub fn qnr_precision(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - enable whether to add '00' after 'ff'"]
    #[inline(always)]
    pub fn ff_check_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - 0:yuv444,1:yuv422, 2:yuv420"]
    #[inline(always)]
    pub fn sample_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - 1:use linklist to configure dma"]
    #[inline(always)]
    pub fn dma_linklist_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 0:normal mode,1:debug mode for direct output from input"]
    #[inline(always)]
    pub fn debug_direct_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 0:use non-fifo way to access qnr ram,1:use fifo way to access qnr ram"]
    #[inline(always)]
    pub fn qnr_fifo_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - choose luminance quntization table id(TBD)"]
    #[inline(always)]
    pub fn lqnr_tbl_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:12 - choose chrominance quntization table id (TBD)"]
    #[inline(always)]
    pub fn cqnr_tbl_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - configure picture's color space:0-rb888,1-yuv422,2-rgb565, 3-gray"]
    #[inline(always)]
    pub fn color_space(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - 0:use non-fifo way to write dht len_total/codemin/value table,1:use fifo way to write dht len_total/codemin/value table. Reading dht len_total/codemin/value table only has nonfifo way"]
    #[inline(always)]
    pub fn dht_fifo_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - force memory's clock enabled"]
    #[inline(always)]
    pub fn mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:22 - decode pause period to trigger decode_timeout int, the timeout periods =2 power (reg_decode_timeout_thres) -1"]
    #[inline(always)]
    pub fn decode_timeout_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x3f) as u8)
    }
    #[doc = "Bit 23 - 0: software use reset to abort decode process ,1: decoder abort decode process by itself"]
    #[inline(always)]
    pub fn decode_timeout_task_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - when set to 1, soft reset JPEG module except jpeg_reg module"]
    #[inline(always)]
    pub fn soft_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - fifo reset"]
    #[inline(always)]
    pub fn fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reverse the source color pixel"]
    #[inline(always)]
    pub fn pixel_rev(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - set this bit to add EOI of '0xffd9' at the end of bitstream"]
    #[inline(always)]
    pub fn tailer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - set this bit to pause jpeg encoding"]
    #[inline(always)]
    pub fn pause_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 0: no operation,1:force jpeg memory to power down"]
    #[inline(always)]
    pub fn mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: no operation,1:force jpeg memory to power up"]
    #[inline(always)]
    pub fn mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 0:encoder mode, 1: decoder mode"]
    #[inline(always)]
    pub fn mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - fsm reset"]
    #[inline(always)]
    pub fn fsm_rst(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - start to compress a new pic(in dma reg mode)"]
    #[inline(always)]
    pub fn jpeg_start(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 0:8bit qnr,1:12bit qnr(TBD)"]
    #[inline(always)]
    pub fn qnr_precision(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - enable whether to add '00' after 'ff'"]
    #[inline(always)]
    pub fn ff_check_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - 0:yuv444,1:yuv422, 2:yuv420"]
    #[inline(always)]
    pub fn sample_sel(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 7 - 0:normal mode,1:debug mode for direct output from input"]
    #[inline(always)]
    pub fn debug_direct_out_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 0:use non-fifo way to access qnr ram,1:use fifo way to access qnr ram"]
    #[inline(always)]
    pub fn qnr_fifo_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:10 - choose luminance quntization table id(TBD)"]
    #[inline(always)]
    pub fn lqnr_tbl_sel(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bits 11:12 - choose chrominance quntization table id (TBD)"]
    #[inline(always)]
    pub fn cqnr_tbl_sel(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:14 - configure picture's color space:0-rb888,1-yuv422,2-rgb565, 3-gray"]
    #[inline(always)]
    pub fn color_space(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bit 15 - 0:use non-fifo way to write dht len_total/codemin/value table,1:use fifo way to write dht len_total/codemin/value table. Reading dht len_total/codemin/value table only has nonfifo way"]
    #[inline(always)]
    pub fn dht_fifo_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - force memory's clock enabled"]
    #[inline(always)]
    pub fn mem_clk_force_on(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:22 - decode pause period to trigger decode_timeout int, the timeout periods =2 power (reg_decode_timeout_thres) -1"]
    #[inline(always)]
    pub fn decode_timeout_thres(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 6> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 6>>::new(self, 17)
    }
    #[doc = "Bit 23 - 0: software use reset to abort decode process ,1: decoder abort decode process by itself"]
    #[inline(always)]
    pub fn decode_timeout_task_sel(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - when set to 1, soft reset JPEG module except jpeg_reg module"]
    #[inline(always)]
    pub fn soft_rst(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - fifo reset"]
    #[inline(always)]
    pub fn fifo_rst(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - reverse the source color pixel"]
    #[inline(always)]
    pub fn pixel_rev(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - set this bit to add EOI of '0xffd9' at the end of bitstream"]
    #[inline(always)]
    pub fn tailer_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - set this bit to pause jpeg encoding"]
    #[inline(always)]
    pub fn pause_en(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - 0: no operation,1:force jpeg memory to power down"]
    #[inline(always)]
    pub fn mem_force_pd(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 0: no operation,1:force jpeg memory to power up"]
    #[inline(always)]
    pub fn mem_force_pu(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 0:encoder mode, 1: decoder mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`CONFIG` register"]
pub struct CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_8958;
}
