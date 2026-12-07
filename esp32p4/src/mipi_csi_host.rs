#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - NA"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - NA"]
    #[inline(always)]
    pub const fn n_lanes(self) -> N_LANES {
        unsafe { <N_LANES>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn csi2_resetn(self) -> CSI2_RESETN {
        unsafe { <CSI2_RESETN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - NA"]
    #[inline(always)]
    pub const fn int_st_main(self) -> INT_ST_MAIN {
        unsafe { <INT_ST_MAIN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn phy_shutdownz(self) -> PHY_SHUTDOWNZ {
        unsafe { <PHY_SHUTDOWNZ>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - NA"]
    #[inline(always)]
    pub const fn dphy_rstz(self) -> DPHY_RSTZ {
        unsafe { <DPHY_RSTZ>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - NA"]
    #[inline(always)]
    pub const fn phy_rx(self) -> PHY_RX {
        unsafe { <PHY_RX>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - NA"]
    #[inline(always)]
    pub const fn phy_stopstate(self) -> PHY_STOPSTATE {
        unsafe { <PHY_STOPSTATE>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn phy_test_ctrl0(self) -> PHY_TEST_CTRL0 {
        unsafe { <PHY_TEST_CTRL0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - NA"]
    #[inline(always)]
    pub const fn phy_test_ctrl1(self) -> PHY_TEST_CTRL1 {
        unsafe { <PHY_TEST_CTRL1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0xc8 - NA"]
    #[inline(always)]
    pub const fn vc_extension(self) -> VC_EXTENSION {
        unsafe { <VC_EXTENSION>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - NA"]
    #[inline(always)]
    pub const fn phy_cal(self) -> PHY_CAL {
        unsafe { <PHY_CAL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xe0 - NA"]
    #[inline(always)]
    pub const fn int_st_phy_fatal(self) -> INT_ST_PHY_FATAL {
        unsafe { <INT_ST_PHY_FATAL>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - NA"]
    #[inline(always)]
    pub const fn int_msk_phy_fatal(self) -> INT_MSK_PHY_FATAL {
        unsafe { <INT_MSK_PHY_FATAL>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - NA"]
    #[inline(always)]
    pub const fn int_force_phy_fatal(self) -> INT_FORCE_PHY_FATAL {
        unsafe { <INT_FORCE_PHY_FATAL>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xf0 - NA"]
    #[inline(always)]
    pub const fn int_st_pkt_fatal(self) -> INT_ST_PKT_FATAL {
        unsafe { <INT_ST_PKT_FATAL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - NA"]
    #[inline(always)]
    pub const fn int_msk_pkt_fatal(self) -> INT_MSK_PKT_FATAL {
        unsafe { <INT_MSK_PKT_FATAL>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - NA"]
    #[inline(always)]
    pub const fn int_force_pkt_fatal(self) -> INT_FORCE_PKT_FATAL {
        unsafe { <INT_FORCE_PKT_FATAL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x110 - NA"]
    #[inline(always)]
    pub const fn int_st_phy(self) -> INT_ST_PHY {
        unsafe { <INT_ST_PHY>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - NA"]
    #[inline(always)]
    pub const fn int_msk_phy(self) -> INT_MSK_PHY {
        unsafe { <INT_MSK_PHY>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - NA"]
    #[inline(always)]
    pub const fn int_force_phy(self) -> INT_FORCE_PHY {
        unsafe { <INT_FORCE_PHY>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x280 - NA"]
    #[inline(always)]
    pub const fn int_st_bndry_frame_fatal(self) -> INT_ST_BNDRY_FRAME_FATAL {
        unsafe { <INT_ST_BNDRY_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - NA"]
    #[inline(always)]
    pub const fn int_msk_bndry_frame_fatal(self) -> INT_MSK_BNDRY_FRAME_FATAL {
        unsafe { <INT_MSK_BNDRY_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - NA"]
    #[inline(always)]
    pub const fn int_force_bndry_frame_fatal(self) -> INT_FORCE_BNDRY_FRAME_FATAL {
        unsafe { <INT_FORCE_BNDRY_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x290 - NA"]
    #[inline(always)]
    pub const fn int_st_seq_frame_fatal(self) -> INT_ST_SEQ_FRAME_FATAL {
        unsafe { <INT_ST_SEQ_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - NA"]
    #[inline(always)]
    pub const fn int_msk_seq_frame_fatal(self) -> INT_MSK_SEQ_FRAME_FATAL {
        unsafe { <INT_MSK_SEQ_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - NA"]
    #[inline(always)]
    pub const fn int_force_seq_frame_fatal(self) -> INT_FORCE_SEQ_FRAME_FATAL {
        unsafe { <INT_FORCE_SEQ_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x2a0 - NA"]
    #[inline(always)]
    pub const fn int_st_crc_frame_fatal(self) -> INT_ST_CRC_FRAME_FATAL {
        unsafe { <INT_ST_CRC_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - NA"]
    #[inline(always)]
    pub const fn int_msk_crc_frame_fatal(self) -> INT_MSK_CRC_FRAME_FATAL {
        unsafe { <INT_MSK_CRC_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - NA"]
    #[inline(always)]
    pub const fn int_force_crc_frame_fatal(self) -> INT_FORCE_CRC_FRAME_FATAL {
        unsafe { <INT_FORCE_CRC_FRAME_FATAL>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2b0 - NA"]
    #[inline(always)]
    pub const fn int_st_pld_crc_fatal(self) -> INT_ST_PLD_CRC_FATAL {
        unsafe { <INT_ST_PLD_CRC_FATAL>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - NA"]
    #[inline(always)]
    pub const fn int_msk_pld_crc_fatal(self) -> INT_MSK_PLD_CRC_FATAL {
        unsafe { <INT_MSK_PLD_CRC_FATAL>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - NA"]
    #[inline(always)]
    pub const fn int_force_pld_crc_fatal(self) -> INT_FORCE_PLD_CRC_FATAL {
        unsafe { <INT_FORCE_PLD_CRC_FATAL>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2c0 - NA"]
    #[inline(always)]
    pub const fn int_st_data_id(self) -> INT_ST_DATA_ID {
        unsafe { <INT_ST_DATA_ID>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - NA"]
    #[inline(always)]
    pub const fn int_msk_data_id(self) -> INT_MSK_DATA_ID {
        unsafe { <INT_MSK_DATA_ID>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - NA"]
    #[inline(always)]
    pub const fn int_force_data_id(self) -> INT_FORCE_DATA_ID {
        unsafe { <INT_FORCE_DATA_ID>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2d0 - NA"]
    #[inline(always)]
    pub const fn int_st_ecc_corrected(self) -> INT_ST_ECC_CORRECTED {
        unsafe { <INT_ST_ECC_CORRECTED>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - NA"]
    #[inline(always)]
    pub const fn int_msk_ecc_corrected(self) -> INT_MSK_ECC_CORRECTED {
        unsafe { <INT_MSK_ECC_CORRECTED>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - NA"]
    #[inline(always)]
    pub const fn int_force_ecc_corrected(self) -> INT_FORCE_ECC_CORRECTED {
        unsafe { <INT_FORCE_ECC_CORRECTED>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x300 - NA"]
    #[inline(always)]
    pub const fn scrambling(self) -> SCRAMBLING {
        unsafe { <SCRAMBLING>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x304 - NA"]
    #[inline(always)]
    pub const fn scrambling_seed1(self) -> SCRAMBLING_SEED1 {
        unsafe { <SCRAMBLING_SEED1>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - NA"]
    #[inline(always)]
    pub const fn scrambling_seed2(self) -> SCRAMBLING_SEED2 {
        unsafe { <SCRAMBLING_SEED2>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
}
#[doc = "NA\n\nRead-only, reset value `0x3135_302a`. Fields: [`R`](version::R)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "NA"]
pub mod version;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](n_lanes::R), [`W`](n_lanes::W)."]
pub type N_LANES = crate::Reg<n_lanes::N_LANES_SPEC>;
#[doc = "NA"]
pub mod n_lanes;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](csi2_resetn::R), [`W`](csi2_resetn::W)."]
pub type CSI2_RESETN = crate::Reg<csi2_resetn::CSI2_RESETN_SPEC>;
#[doc = "NA"]
pub mod csi2_resetn;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_main::R)."]
pub type INT_ST_MAIN = crate::Reg<int_st_main::INT_ST_MAIN_SPEC>;
#[doc = "NA"]
pub mod int_st_main;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_shutdownz::R), [`W`](phy_shutdownz::W)."]
pub type PHY_SHUTDOWNZ = crate::Reg<phy_shutdownz::PHY_SHUTDOWNZ_SPEC>;
#[doc = "NA"]
pub mod phy_shutdownz;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dphy_rstz::R), [`W`](dphy_rstz::W)."]
pub type DPHY_RSTZ = crate::Reg<dphy_rstz::DPHY_RSTZ_SPEC>;
#[doc = "NA"]
pub mod dphy_rstz;
#[doc = "NA\n\nRead-only, reset value `0x0001_0000`. Fields: [`R`](phy_rx::R)."]
pub type PHY_RX = crate::Reg<phy_rx::PHY_RX_SPEC>;
#[doc = "NA"]
pub mod phy_rx;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](phy_stopstate::R)."]
pub type PHY_STOPSTATE = crate::Reg<phy_stopstate::PHY_STOPSTATE_SPEC>;
#[doc = "NA"]
pub mod phy_stopstate;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](phy_test_ctrl0::R), [`W`](phy_test_ctrl0::W)."]
pub type PHY_TEST_CTRL0 = crate::Reg<phy_test_ctrl0::PHY_TEST_CTRL0_SPEC>;
#[doc = "NA"]
pub mod phy_test_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_test_ctrl1::R), [`W`](phy_test_ctrl1::W)."]
pub type PHY_TEST_CTRL1 = crate::Reg<phy_test_ctrl1::PHY_TEST_CTRL1_SPEC>;
#[doc = "NA"]
pub mod phy_test_ctrl1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vc_extension::R), [`W`](vc_extension::W)."]
pub type VC_EXTENSION = crate::Reg<vc_extension::VC_EXTENSION_SPEC>;
#[doc = "NA"]
pub mod vc_extension;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](phy_cal::R)."]
pub type PHY_CAL = crate::Reg<phy_cal::PHY_CAL_SPEC>;
#[doc = "NA"]
pub mod phy_cal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_phy_fatal::R)."]
pub type INT_ST_PHY_FATAL = crate::Reg<int_st_phy_fatal::INT_ST_PHY_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_phy_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_phy_fatal::R), [`W`](int_msk_phy_fatal::W)."]
pub type INT_MSK_PHY_FATAL = crate::Reg<int_msk_phy_fatal::INT_MSK_PHY_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_phy_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_phy_fatal::R), [`W`](int_force_phy_fatal::W)."]
pub type INT_FORCE_PHY_FATAL = crate::Reg<int_force_phy_fatal::INT_FORCE_PHY_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_phy_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_pkt_fatal::R)."]
pub type INT_ST_PKT_FATAL = crate::Reg<int_st_pkt_fatal::INT_ST_PKT_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_pkt_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_pkt_fatal::R), [`W`](int_msk_pkt_fatal::W)."]
pub type INT_MSK_PKT_FATAL = crate::Reg<int_msk_pkt_fatal::INT_MSK_PKT_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_pkt_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_pkt_fatal::R), [`W`](int_force_pkt_fatal::W)."]
pub type INT_FORCE_PKT_FATAL = crate::Reg<int_force_pkt_fatal::INT_FORCE_PKT_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_pkt_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_phy::R)."]
pub type INT_ST_PHY = crate::Reg<int_st_phy::INT_ST_PHY_SPEC>;
#[doc = "NA"]
pub mod int_st_phy;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_phy::R), [`W`](int_msk_phy::W)."]
pub type INT_MSK_PHY = crate::Reg<int_msk_phy::INT_MSK_PHY_SPEC>;
#[doc = "NA"]
pub mod int_msk_phy;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_phy::R), [`W`](int_force_phy::W)."]
pub type INT_FORCE_PHY = crate::Reg<int_force_phy::INT_FORCE_PHY_SPEC>;
#[doc = "NA"]
pub mod int_force_phy;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_bndry_frame_fatal::R)."]
pub type INT_ST_BNDRY_FRAME_FATAL =
    crate::Reg<int_st_bndry_frame_fatal::INT_ST_BNDRY_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_bndry_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_bndry_frame_fatal::R), [`W`](int_msk_bndry_frame_fatal::W)."]
pub type INT_MSK_BNDRY_FRAME_FATAL =
    crate::Reg<int_msk_bndry_frame_fatal::INT_MSK_BNDRY_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_bndry_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_bndry_frame_fatal::R), [`W`](int_force_bndry_frame_fatal::W)."]
pub type INT_FORCE_BNDRY_FRAME_FATAL =
    crate::Reg<int_force_bndry_frame_fatal::INT_FORCE_BNDRY_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_bndry_frame_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_seq_frame_fatal::R)."]
pub type INT_ST_SEQ_FRAME_FATAL = crate::Reg<int_st_seq_frame_fatal::INT_ST_SEQ_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_seq_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_seq_frame_fatal::R), [`W`](int_msk_seq_frame_fatal::W)."]
pub type INT_MSK_SEQ_FRAME_FATAL =
    crate::Reg<int_msk_seq_frame_fatal::INT_MSK_SEQ_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_seq_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_seq_frame_fatal::R), [`W`](int_force_seq_frame_fatal::W)."]
pub type INT_FORCE_SEQ_FRAME_FATAL =
    crate::Reg<int_force_seq_frame_fatal::INT_FORCE_SEQ_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_seq_frame_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_crc_frame_fatal::R)."]
pub type INT_ST_CRC_FRAME_FATAL = crate::Reg<int_st_crc_frame_fatal::INT_ST_CRC_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_crc_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_crc_frame_fatal::R), [`W`](int_msk_crc_frame_fatal::W)."]
pub type INT_MSK_CRC_FRAME_FATAL =
    crate::Reg<int_msk_crc_frame_fatal::INT_MSK_CRC_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_crc_frame_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_crc_frame_fatal::R), [`W`](int_force_crc_frame_fatal::W)."]
pub type INT_FORCE_CRC_FRAME_FATAL =
    crate::Reg<int_force_crc_frame_fatal::INT_FORCE_CRC_FRAME_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_crc_frame_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_pld_crc_fatal::R)."]
pub type INT_ST_PLD_CRC_FATAL = crate::Reg<int_st_pld_crc_fatal::INT_ST_PLD_CRC_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_st_pld_crc_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_pld_crc_fatal::R), [`W`](int_msk_pld_crc_fatal::W)."]
pub type INT_MSK_PLD_CRC_FATAL = crate::Reg<int_msk_pld_crc_fatal::INT_MSK_PLD_CRC_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_msk_pld_crc_fatal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_pld_crc_fatal::R), [`W`](int_force_pld_crc_fatal::W)."]
pub type INT_FORCE_PLD_CRC_FATAL =
    crate::Reg<int_force_pld_crc_fatal::INT_FORCE_PLD_CRC_FATAL_SPEC>;
#[doc = "NA"]
pub mod int_force_pld_crc_fatal;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_data_id::R)."]
pub type INT_ST_DATA_ID = crate::Reg<int_st_data_id::INT_ST_DATA_ID_SPEC>;
#[doc = "NA"]
pub mod int_st_data_id;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_data_id::R), [`W`](int_msk_data_id::W)."]
pub type INT_MSK_DATA_ID = crate::Reg<int_msk_data_id::INT_MSK_DATA_ID_SPEC>;
#[doc = "NA"]
pub mod int_msk_data_id;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_data_id::R), [`W`](int_force_data_id::W)."]
pub type INT_FORCE_DATA_ID = crate::Reg<int_force_data_id::INT_FORCE_DATA_ID_SPEC>;
#[doc = "NA"]
pub mod int_force_data_id;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st_ecc_corrected::R)."]
pub type INT_ST_ECC_CORRECTED = crate::Reg<int_st_ecc_corrected::INT_ST_ECC_CORRECTED_SPEC>;
#[doc = "NA"]
pub mod int_st_ecc_corrected;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk_ecc_corrected::R), [`W`](int_msk_ecc_corrected::W)."]
pub type INT_MSK_ECC_CORRECTED = crate::Reg<int_msk_ecc_corrected::INT_MSK_ECC_CORRECTED_SPEC>;
#[doc = "NA"]
pub mod int_msk_ecc_corrected;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force_ecc_corrected::R), [`W`](int_force_ecc_corrected::W)."]
pub type INT_FORCE_ECC_CORRECTED =
    crate::Reg<int_force_ecc_corrected::INT_FORCE_ECC_CORRECTED_SPEC>;
#[doc = "NA"]
pub mod int_force_ecc_corrected;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](scrambling::R), [`W`](scrambling::W)."]
pub type SCRAMBLING = crate::Reg<scrambling::SCRAMBLING_SPEC>;
#[doc = "NA"]
pub mod scrambling;
#[doc = "NA\n\nRead-write, reset value `0x1008`. Fields: [`R`](scrambling_seed1::R), [`W`](scrambling_seed1::W)."]
pub type SCRAMBLING_SEED1 = crate::Reg<scrambling_seed1::SCRAMBLING_SEED1_SPEC>;
#[doc = "NA"]
pub mod scrambling_seed1;
#[doc = "NA\n\nRead-write, reset value `0x1188`. Fields: [`R`](scrambling_seed2::R), [`W`](scrambling_seed2::W)."]
pub type SCRAMBLING_SEED2 = crate::Reg<scrambling_seed2::SCRAMBLING_SEED2_SPEC>;
#[doc = "NA"]
pub mod scrambling_seed2;
