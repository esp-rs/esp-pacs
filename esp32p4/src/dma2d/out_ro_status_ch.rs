#[doc = "Register `OUT_RO_STATUS_CH%s` reader"]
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
    #[doc = "Bits 0:5 - The register stores the byte number of the data in color convert Tx FIFO for channel 0."]
    #[inline(always)]
    pub fn outfifo_ro_cnt_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - The register stores the state of read ram of reorder"]
    #[inline(always)]
    pub fn out_ro_wr_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - The register stores the state of write ram of reorder"]
    #[inline(always)]
    pub fn out_ro_rd_state_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:13 - the number of bytes contained in a pixel at TX channel 0: 1byte 1: 1.5bytes 2 : 2bytes 3: 2.5bytes 4: 3bytes 5: 4bytes"]
    #[inline(always)]
    pub fn out_pixel_byte_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x0f) as u8)
    }
    #[doc = "Bits 14:17 - the number of macro blocks contained in a burst of data at TX channel"]
    #[inline(always)]
    pub fn out_burst_block_num_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
}
#[doc = "`OUT_RO_STATUS_CH%s` register"]
pub struct OUT_RO_STATUS_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_RO_STATUS_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
