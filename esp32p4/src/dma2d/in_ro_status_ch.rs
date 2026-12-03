#[doc = "Register `IN_RO_STATUS_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - The register stores the byte number of the data in color convert Rx FIFO for channel 0."]
    #[inline(always)]
    pub fn infifo_ro_cnt_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:6 - The register stores the state of read ram of reorder"]
    #[inline(always)]
    pub fn in_ro_wr_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:8 - The register stores the state of write ram of reorder"]
    #[inline(always)]
    pub fn in_ro_rd_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:12 - the number of bytes contained in a pixel at RX channel 0: 1byte 1: 1.5bytes 2 : 2bytes 3: 2.5bytes 4: 3bytes 5: 4bytes"]
    #[inline(always)]
    pub fn in_pixel_byte_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:16 - the number of macro blocks contained in a burst of data at RX channel"]
    #[inline(always)]
    pub fn in_burst_block_num_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x0f) as u8)
    }
}
#[doc = "`IN_RO_STATUS_CH%s` register"]
pub struct IN_RO_STATUS_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_RO_STATUS_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
